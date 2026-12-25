use std::sync::Arc;

use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::domain::auth::AuditEntry;
use crate::domain::fleet::{
    classify_expiry, compute_efficiency, compute_trip_distance, normalize_plate, ComplianceAlert,
    ComplianceLevel, Driver, DriverStatus, FuelLog, ServiceLog, Trip, TripStatus, Vehicle,
    VehicleStatus, VehicleType,
};
use crate::error::AppError;
use crate::ports::{
    AuditRepo, CreateDriverInput, CreateFuelLogInput, CreateServiceLogInput, CreateTripInput,
    CreateVehicleInput, DriverRepo, EventBroker, FuelRepo, MaintenanceRepo, TripRepo, VehicleRepo,
};
use crate::services::auth_service::Claims;

pub struct FleetService {
    vehicles: Arc<dyn VehicleRepo>,
    drivers: Arc<dyn DriverRepo>,
    trips: Arc<dyn TripRepo>,
    maintenance: Arc<dyn MaintenanceRepo>,
    fuel: Arc<dyn FuelRepo>,
    audits: Arc<dyn AuditRepo>,
    broker: Arc<dyn EventBroker>,
}

impl FleetService {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        vehicles: Arc<dyn VehicleRepo>,
        drivers: Arc<dyn DriverRepo>,
        trips: Arc<dyn TripRepo>,
        maintenance: Arc<dyn MaintenanceRepo>,
        fuel: Arc<dyn FuelRepo>,
        audits: Arc<dyn AuditRepo>,
        broker: Arc<dyn EventBroker>,
    ) -> Self {
        Self {
            vehicles,
            drivers,
            trips,
            maintenance,
            fuel,
            audits,
            broker,
        }
    }

    async fn audit(&self, actor: &Claims, action: &str, entity_type: &str, entity_id: Uuid, payload: Value) {
        let _ = self
            .audits
            .record(&AuditEntry {
                id: Uuid::new_v4(),
                actor_user_id: Uuid::parse_str(&actor.sub).ok(),
                action: action.to_string(),
                entity_type: entity_type.to_string(),
                entity_id: entity_id.to_string(),
                payload,
                created_at: Utc::now(),
            })
            .await;
    }

    // ─── Module 1: Vehicles & Drivers ─────────────────────────────────────────

    pub async fn create_vehicle(
        &self,
        actor: &Claims,
        mut input: CreateVehicleInput,
    ) -> Result<Vehicle, AppError> {
        if !actor.role.can_dispatch() {
            return Err(AppError::Forbidden("Dispatcher or Admin role required".to_string()));
        }
        input.plate_number = normalize_plate(&input.plate_number).map_err(AppError::Validation)?;
        if input.brand.trim().is_empty() || input.model.trim().is_empty() {
            return Err(AppError::Validation("Brand and model are required".to_string()));
        }
        if input.odometer_km < 0 {
            return Err(AppError::Validation("Odometer cannot be negative".to_string()));
        }
        let created = self.vehicles.create(input).await?;
        self.audit(actor, "vehicle.create", "vehicle", created.id, json!({ "plate": created.plate_number })).await;
        Ok(created)
    }

    pub async fn list_vehicles(
        &self,
        search: Option<&str>,
        status: Option<VehicleStatus>,
        vehicle_type: Option<VehicleType>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Vehicle>, AppError> {
        self.vehicles
            .list(search, status, vehicle_type, limit.clamp(1, 100), offset.max(0))
            .await
    }

    pub async fn create_driver(
        &self,
        actor: &Claims,
        input: CreateDriverInput,
    ) -> Result<Driver, AppError> {
        if !actor.role.can_dispatch() {
            return Err(AppError::Forbidden("Dispatcher or Admin role required".to_string()));
        }
        if input.full_name.trim().is_empty() || input.phone_wa.trim().is_empty() {
            return Err(AppError::Validation("full_name and phone_wa are required".to_string()));
        }
        let created = self.drivers.create(input).await?;
        self.audit(actor, "driver.create", "driver", created.id, json!({ "name": created.full_name })).await;
        Ok(created)
    }

    pub async fn list_drivers(
        &self,
        search: Option<&str>,
        status: Option<DriverStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Driver>, AppError> {
        self.drivers
            .list(search, status, limit.clamp(1, 100), offset.max(0))
            .await
    }

    // ─── Module 2: Trips & Dispatch ───────────────────────────────────────────

    pub async fn create_trip(
        &self,
        actor: &Claims,
        mut input: CreateTripInput,
    ) -> Result<Trip, AppError> {
        if !actor.role.can_dispatch() {
            return Err(AppError::Forbidden("Dispatcher or Admin role required".to_string()));
        }
        if input.origin.trim().is_empty() || input.destination.trim().is_empty() {
            return Err(AppError::Validation("origin and destination are required".to_string()));
        }
        let vehicle = self
            .vehicles
            .find_by_id(input.vehicle_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vehicle not found".to_string()))?;
        if vehicle.status != VehicleStatus::Available {
            return Err(AppError::Conflict("Vehicle is not available".to_string()));
        }
        let _driver = self
            .drivers
            .find_by_id(input.driver_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Driver not found".to_string()))?;

        if self.trips.has_active_trip_for_vehicle(input.vehicle_id).await? {
            return Err(AppError::Conflict("Vehicle already has an active trip".to_string()));
        }
        if self.trips.has_active_trip_for_driver(input.driver_id).await? {
            return Err(AppError::Conflict("Driver already has an active trip".to_string()));
        }

        input.created_by = Uuid::parse_str(&actor.sub).ok();
        let trip = self.trips.create(input).await?;
        self.audit(actor, "trip.create", "trip", trip.id, json!({ "status": "scheduled" })).await;
        let _ = self
            .broker
            .publish(
                &format!("fleet.trips.{}", trip.id),
                serde_json::to_vec(&trip).unwrap_or_default().as_slice(),
            )
            .await;
        Ok(trip)
    }

    pub async fn list_trips(
        &self,
        status: Option<TripStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Trip>, AppError> {
        self.trips
            .list(status, limit.clamp(1, 100), offset.max(0))
            .await
    }

    pub async fn start_trip(
        &self,
        actor: &Claims,
        trip_id: Uuid,
        start_odometer_km: i64,
    ) -> Result<Trip, AppError> {
        let trip = self
            .trips
            .find_by_id(trip_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Trip not found".to_string()))?;
        self.ensure_trip_access(actor, &trip).await?;
        if !trip.status.can_transition_to(TripStatus::InProgress) {
            return Err(AppError::Conflict("Trip cannot be started from current status".to_string()));
        }
        let vehicle = self
            .vehicles
            .find_by_id(trip.vehicle_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Vehicle not found".to_string()))?;
        if start_odometer_km < vehicle.odometer_km {
            return Err(AppError::Validation(
                "start_odometer_km cannot be less than current vehicle odometer".to_string(),
            ));
        }

        let updated = self.trips.mark_started(trip_id, start_odometer_km).await?;
        let _ = self
            .vehicles
            .update_status_and_odometer(trip.vehicle_id, VehicleStatus::OnTrip, Some(start_odometer_km))
            .await;
        let _ = self.drivers.update_status(trip.driver_id, DriverStatus::OnDuty).await;
        self.audit(actor, "trip.start", "trip", trip_id, json!({ "start_odometer_km": start_odometer_km })).await;
        let _ = self
            .broker
            .publish(
                &format!("fleet.trips.{trip_id}"),
                serde_json::to_vec(&updated).unwrap_or_default().as_slice(),
            )
            .await;
        Ok(updated)
    }

    pub async fn complete_trip(
        &self,
        actor: &Claims,
        trip_id: Uuid,
        end_odometer_km: i64,
    ) -> Result<Trip, AppError> {
        let trip = self
            .trips
            .find_by_id(trip_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Trip not found".to_string()))?;
        self.ensure_trip_access(actor, &trip).await?;
        if !trip.status.can_transition_to(TripStatus::Completed) {
            return Err(AppError::Conflict("Trip cannot be completed from current status".to_string()));
        }
        let start_km = trip.start_odometer_km.unwrap_or(0);
        let distance_km = compute_trip_distance(start_km, end_odometer_km).map_err(AppError::Validation)?;

        let updated = self
            .trips
            .mark_completed(trip_id, end_odometer_km, distance_km)
            .await?;
        let _ = self
            .vehicles
            .update_status_and_odometer(trip.vehicle_id, VehicleStatus::Available, Some(end_odometer_km))
            .await;
        let _ = self.drivers.update_status(trip.driver_id, DriverStatus::Available).await;
        self.audit(
            actor,
            "trip.complete",
            "trip",
            trip_id,
            json!({ "end_odometer_km": end_odometer_km, "distance_km": distance_km }),
        )
        .await;
        let _ = self
            .broker
            .publish(
                &format!("fleet.trips.{trip_id}"),
                serde_json::to_vec(&updated).unwrap_or_default().as_slice(),
            )
            .await;
        Ok(updated)
    }

    pub async fn cancel_trip(&self, actor: &Claims, trip_id: Uuid) -> Result<Trip, AppError> {
        if !actor.role.can_dispatch() {
            return Err(AppError::Forbidden("Dispatcher or Admin role required".to_string()));
        }
        let trip = self
            .trips
            .find_by_id(trip_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Trip not found".to_string()))?;
        if !trip.status.can_transition_to(TripStatus::Cancelled) {
            return Err(AppError::Conflict("Trip cannot be cancelled".to_string()));
        }
        let updated = self.trips.mark_cancelled(trip_id).await?;
        let _ = self
            .vehicles
            .update_status_and_odometer(trip.vehicle_id, VehicleStatus::Available, None)
            .await;
        let _ = self.drivers.update_status(trip.driver_id, DriverStatus::Available).await;
        self.audit(actor, "trip.cancel", "trip", trip_id, json!({})).await;
        Ok(updated)
    }

    // ─── Driver self-service (anti-IDOR) ──────────────────────────────────────

    pub async fn my_driver(&self, actor: &Claims) -> Result<Driver, AppError> {
        let uid = Uuid::parse_str(&actor.sub)
            .map_err(|_| AppError::Unauthorized("Invalid subject".to_string()))?;
        self.drivers.find_by_user_id(uid).await?.ok_or_else(|| {
            AppError::NotFound("No driver profile is linked to this account".to_string())
        })
    }

    async fn ensure_trip_access(&self, actor: &Claims, trip: &Trip) -> Result<(), AppError> {
        if actor.role.can_dispatch() {
            return Ok(());
        }
        let me = self.my_driver(actor).await?;
        if me.id != trip.driver_id {
            return Err(AppError::Forbidden(
                "This trip is not assigned to you".to_string(),
            ));
        }
        Ok(())
    }

    pub async fn my_profile(&self, actor: &Claims) -> Result<(Driver, Option<Vehicle>), AppError> {
        let me = self.my_driver(actor).await?;
        let vehicle = match me.assigned_vehicle_id {
            Some(vid) => self.vehicles.find_by_id(vid).await?,
            None => None,
        };
        Ok((me, vehicle))
    }

    pub async fn my_trips(
        &self,
        actor: &Claims,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Trip>, Vec<Vehicle>), AppError> {
        let me = self.my_driver(actor).await?;
        let trips = self
            .trips
            .list_by_driver(me.id, limit.clamp(1, 100), offset.max(0))
            .await?;
        let mut ids: Vec<Uuid> = trips.iter().map(|t| t.vehicle_id).collect();
        if let Some(av) = me.assigned_vehicle_id {
            ids.push(av);
        }
        ids.sort();
        ids.dedup();
        let mut vehicles = Vec::with_capacity(ids.len());
        for vid in ids {
            if let Some(v) = self.vehicles.find_by_id(vid).await? {
                vehicles.push(v);
            }
        }
        Ok((trips, vehicles))
    }

    pub async fn my_fuel(
        &self,
        actor: &Claims,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FuelLog>, AppError> {
        let me = self.my_driver(actor).await?;
        self.fuel
            .list_by_driver(me.id, limit.clamp(1, 100), offset.max(0))
            .await
    }

    pub async fn live_board(&self) -> Result<Value, AppError> {
        let vehicles = self.vehicles.list_all().await?;
        let active_trips = self.trips.list(Some(TripStatus::InProgress), 50, 0).await?;
        let idle = vehicles.iter().filter(|v| v.status == VehicleStatus::Available).count();
        let on_trip = vehicles.iter().filter(|v| v.status == VehicleStatus::OnTrip).count();
        let workshop = vehicles.iter().filter(|v| v.status == VehicleStatus::Maintenance).count();

        Ok(json!({
            "summary": {
                "total_vehicles": vehicles.len(),
                "available": idle,
                "on_trip": on_trip,
                "maintenance": workshop,
                "active_trips": active_trips.len()
            },
            "active_trips": active_trips
        }))
    }

    // ─── Module 3: Maintenance & Compliance Alerts ────────────────────────────

    pub async fn create_service_log(
        &self,
        actor: &Claims,
        mut input: CreateServiceLogInput,
    ) -> Result<ServiceLog, AppError> {
        if !actor.role.can_dispatch() {
            return Err(AppError::Forbidden("Dispatcher or Admin role required".to_string()));
        }
        if input.cost_rp < 0 {
            return Err(AppError::Validation("cost_rp cannot be negative".to_string()));
        }
        input.created_by = Uuid::parse_str(&actor.sub).ok();
        let log = self.maintenance.create(input).await?;
        self.audit(actor, "maintenance.create", "service_log", log.id, json!({ "cost_rp": log.cost_rp })).await;
        Ok(log)
    }

    pub async fn list_service_logs(
        &self,
        vehicle_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ServiceLog>, AppError> {
        self.maintenance
            .list(vehicle_id, limit.clamp(1, 100), offset.max(0))
            .await
    }

    pub async fn compliance_alerts(&self) -> Result<Value, AppError> {
        let today = Utc::now().date_naive();
        let vehicles = self.vehicles.list_all().await?;
        let drivers = self.drivers.list_all().await?;
        let mut alerts: Vec<ComplianceAlert> = Vec::new();

        for v in vehicles {
            let docs = [
                ("STNK Tahunan", v.stnk_annual_expiry),
                ("STNK 5 Tahun", v.stnk_5year_expiry),
                ("KIR (6 Bulan)", v.kir_expiry),
                ("Asuransi", v.insurance_expiry),
            ];
            for (doc_name, maybe_date) in docs {
                if let Some(exp) = maybe_date {
                    let (level, days) = classify_expiry(today, exp);
                    alerts.push(ComplianceAlert {
                        entity_type: "vehicle".to_string(),
                        entity_id: v.id,
                        label: v.plate_number.clone(),
                        document: doc_name.to_string(),
                        expiry_date: exp,
                        days_remaining: days,
                        level,
                    });
                }
            }
        }

        for d in drivers {
            let (level, days) = classify_expiry(today, d.sim_expiry);
            alerts.push(ComplianceAlert {
                entity_type: "driver".to_string(),
                entity_id: d.id,
                label: d.full_name,
                document: format!("SIM ({})", d.sim_type.as_str().to_uppercase()),
                expiry_date: d.sim_expiry,
                days_remaining: days,
                level,
            });
        }

        alerts.sort_by_key(|a| a.days_remaining);
        let expired = alerts.iter().filter(|a| a.level == ComplianceLevel::Expired).count();
        let due_soon = alerts.iter().filter(|a| a.level == ComplianceLevel::DueSoon).count();
        let valid = alerts.iter().filter(|a| a.level == ComplianceLevel::Valid).count();

        Ok(json!({
            "summary": { "expired": expired, "due_soon": due_soon, "valid": valid },
            "alerts": alerts
        }))
    }

    // ─── Module 4: Fuel Logs & Cost Analytics (Rp) ────────────────────────────

    pub async fn create_fuel_log(
        &self,
        actor: &Claims,
        mut input: CreateFuelLogInput,
    ) -> Result<FuelLog, AppError> {
        if input.liters <= 0.0 || input.total_cost_rp < 0 {
            return Err(AppError::Validation("liters must be > 0 and total_cost_rp >= 0".to_string()));
        }
        if !actor.role.can_dispatch() {
            // Drivers may only log fuel for their assigned vehicle or the vehicle of a trip in progress.
            let me = self.my_driver(actor).await?;
            input.driver_id = Some(me.id);
            let on_trip = self
                .trips
                .list_by_driver(me.id, 20, 0)
                .await?
                .iter()
                .any(|t| t.status == TripStatus::InProgress && t.vehicle_id == input.vehicle_id);
            if me.assigned_vehicle_id != Some(input.vehicle_id) && !on_trip {
                return Err(AppError::Forbidden(
                    "You can only log fuel for your own vehicle".to_string(),
                ));
            }
        }
        input.created_by = Uuid::parse_str(&actor.sub).ok();
        let log = self.fuel.create(input).await?;
        self.audit(actor, "fuel.create", "fuel_log", log.id, json!({ "total_cost_rp": log.total_cost_rp })).await;
        Ok(log)
    }

    pub async fn list_fuel_logs(
        &self,
        vehicle_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FuelLog>, AppError> {
        self.fuel
            .list(vehicle_id, limit.clamp(1, 100), offset.max(0))
            .await
    }

    pub async fn cost_analytics(&self, actor: &Claims) -> Result<Value, AppError> {
        if !actor.role.can_view_analytics() {
            return Err(AppError::Forbidden("Dispatcher or Admin role required".to_string()));
        }
        let (total_liters, fuel_cost_rp) = self.fuel.totals().await?;
        let (maintenance_cost_rp, tax_kir_cost_rp) = self.maintenance.sum_costs_by_type().await?;
        let completed_trips = self.trips.list(Some(TripStatus::Completed), 1000, 0).await?;
        let total_distance_km: i64 = completed_trips.iter().filter_map(|t| t.distance_km).sum();
        let (km_per_liter, rp_per_km) = compute_efficiency(total_distance_km, total_liters, fuel_cost_rp);

        Ok(json!({
            "currency": "IDR",
            "fuel_cost_rp": fuel_cost_rp,
            "maintenance_cost_rp": maintenance_cost_rp,
            "tax_kir_cost_rp": tax_kir_cost_rp,
            "total_cost_rp": fuel_cost_rp + maintenance_cost_rp + tax_kir_cost_rp,
            "total_liters": total_liters,
            "total_distance_km": total_distance_km,
            "efficiency": {
                "km_per_liter": km_per_liter,
                "rp_per_km": rp_per_km
            }
        }))
    }
}
