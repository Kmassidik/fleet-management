use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::domain::fleet::{
    Driver, DriverStatus, FuelLog, FuelType, ServiceLog, ServiceType, SimType, Trip, TripStatus,
    Vehicle, VehicleStatus, VehicleType,
};
use crate::error::AppError;
use crate::ports::{
    CreateDriverInput, CreateFuelLogInput, CreateServiceLogInput, CreateTripInput,
    CreateVehicleInput, DriverRepo, FuelRepo, MaintenanceRepo, TripRepo, UpdateDriverInput,
    UpdateVehicleInput, VehicleRepo,
};

fn db_err(e: sqlx::Error) -> AppError {
    let msg = e.to_string();
    if msg.contains("duplicate key") || msg.contains("unique") {
        AppError::Conflict("Duplicate record already exists".to_string())
    } else if msg.contains("foreign key") {
        AppError::Conflict(
            "This record is still used by trips or logs. Set it to inactive instead.".to_string(),
        )
    } else {
        AppError::Internal(msg)
    }
}

// ─── PgVehicleRepo ────────────────────────────────────────────────────────────

pub struct PgVehicleRepo {
    pool: PgPool,
}

impl PgVehicleRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn row_to_vehicle(r: sqlx::postgres::PgRow) -> Result<Vehicle, AppError> {
        let vt_str: String = r.try_get("vehicle_type").map_err(db_err)?;
        let st_str: String = r.try_get("status").map_err(db_err)?;
        Ok(Vehicle {
            id: r.try_get("id").map_err(db_err)?,
            plate_number: r.try_get("plate_number").map_err(db_err)?,
            brand: r.try_get("brand").map_err(db_err)?,
            model: r.try_get("model").map_err(db_err)?,
            year: r.try_get("year").map_err(db_err)?,
            vehicle_type: VehicleType::parse(&vt_str)
                .ok_or_else(|| AppError::Internal(format!("invalid vehicle_type: {vt_str}")))?,
            odometer_km: r.try_get("odometer_km").map_err(db_err)?,
            status: VehicleStatus::parse(&st_str)
                .ok_or_else(|| AppError::Internal(format!("invalid vehicle status: {st_str}")))?,
            stnk_annual_expiry: r.try_get::<Option<NaiveDate>, _>("stnk_annual_expiry").map_err(db_err)?,
            stnk_5year_expiry: r.try_get::<Option<NaiveDate>, _>("stnk_5year_expiry").map_err(db_err)?,
            kir_expiry: r.try_get::<Option<NaiveDate>, _>("kir_expiry").map_err(db_err)?,
            insurance_expiry: r.try_get::<Option<NaiveDate>, _>("insurance_expiry").map_err(db_err)?,
            created_at: r.try_get::<DateTime<Utc>, _>("created_at").map_err(db_err)?,
            updated_at: r.try_get::<DateTime<Utc>, _>("updated_at").map_err(db_err)?,
        })
    }
}

#[async_trait]
impl VehicleRepo for PgVehicleRepo {
    async fn create(&self, i: CreateVehicleInput) -> Result<Vehicle, AppError> {
        let id = Uuid::new_v4();
        let row = sqlx::query(
            "INSERT INTO vehicles (id, plate_number, brand, model, year, vehicle_type, odometer_km, stnk_annual_expiry, stnk_5year_expiry, kir_expiry, insurance_expiry)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) RETURNING *",
        )
        .bind(id)
        .bind(&i.plate_number)
        .bind(i.brand.trim())
        .bind(i.model.trim())
        .bind(i.year)
        .bind(i.vehicle_type.as_str())
        .bind(i.odometer_km)
        .bind(i.stnk_annual_expiry)
        .bind(i.stnk_5year_expiry)
        .bind(i.kir_expiry)
        .bind(i.insurance_expiry)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_vehicle(row)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Vehicle>, AppError> {
        let row = sqlx::query("SELECT * FROM vehicles WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?;
        row.map(Self::row_to_vehicle).transpose()
    }

    async fn list(
        &self,
        search: Option<&str>,
        status: Option<VehicleStatus>,
        vehicle_type: Option<VehicleType>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Vehicle>, AppError> {
        let pattern = search.map(|s| format!("%{}%", s.trim()));
        let rows = sqlx::query(
            "SELECT * FROM vehicles
             WHERE ($1::text IS NULL OR plate_number ILIKE $1 OR brand ILIKE $1 OR model ILIKE $1)
               AND ($2::text IS NULL OR status = $2)
               AND ($3::text IS NULL OR vehicle_type = $3)
             ORDER BY created_at DESC LIMIT $4 OFFSET $5",
        )
        .bind(pattern)
        .bind(status.map(|s| s.as_str()))
        .bind(vehicle_type.map(|t| t.as_str()))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_vehicle).collect()
    }

    async fn update_status_and_odometer(
        &self,
        id: Uuid,
        status: VehicleStatus,
        odometer_km: Option<i64>,
    ) -> Result<Vehicle, AppError> {
        let row = sqlx::query(
            "UPDATE vehicles SET status = $2, odometer_km = COALESCE($3, odometer_km), updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(status.as_str())
        .bind(odometer_km)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_vehicle(row)
    }

    async fn list_all(&self) -> Result<Vec<Vehicle>, AppError> {
        let rows = sqlx::query("SELECT * FROM vehicles ORDER BY plate_number ASC")
            .fetch_all(&self.pool)
            .await
            .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_vehicle).collect()
    }

    async fn update(&self, id: Uuid, i: UpdateVehicleInput) -> Result<Vehicle, AppError> {
        let row = sqlx::query(
            "UPDATE vehicles SET plate_number = $2, brand = $3, model = $4, year = $5, vehicle_type = $6,
                odometer_km = $7, status = $8, stnk_annual_expiry = $9, stnk_5year_expiry = $10,
                kir_expiry = $11, insurance_expiry = $12, updated_at = NOW()
             WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(&i.plate_number)
        .bind(i.brand.trim())
        .bind(i.model.trim())
        .bind(i.year)
        .bind(i.vehicle_type.as_str())
        .bind(i.odometer_km)
        .bind(i.status.as_str())
        .bind(i.stnk_annual_expiry)
        .bind(i.stnk_5year_expiry)
        .bind(i.kir_expiry)
        .bind(i.insurance_expiry)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        row.map(Self::row_to_vehicle)
            .transpose()?
            .ok_or_else(|| AppError::NotFound("Vehicle not found".to_string()))
    }

    async fn delete_if_unused(&self, id: Uuid) -> Result<bool, AppError> {
        let res = sqlx::query(
            "DELETE FROM vehicles WHERE id = $1
               AND NOT EXISTS (SELECT 1 FROM fuel_logs WHERE vehicle_id = $1)
               AND NOT EXISTS (SELECT 1 FROM service_logs WHERE vehicle_id = $1)",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(res.rows_affected() > 0)
    }
}

// ─── PgDriverRepo ─────────────────────────────────────────────────────────────

pub struct PgDriverRepo {
    pool: PgPool,
}

impl PgDriverRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn row_to_driver(r: sqlx::postgres::PgRow) -> Result<Driver, AppError> {
        let sim_str: String = r.try_get("sim_type").map_err(db_err)?;
        let st_str: String = r.try_get("status").map_err(db_err)?;
        Ok(Driver {
            id: r.try_get("id").map_err(db_err)?,
            user_id: r.try_get("user_id").map_err(db_err)?,
            full_name: r.try_get("full_name").map_err(db_err)?,
            phone_wa: r.try_get("phone_wa").map_err(db_err)?,
            sim_type: SimType::parse(&sim_str)
                .ok_or_else(|| AppError::Internal(format!("invalid sim_type: {sim_str}")))?,
            sim_expiry: r.try_get("sim_expiry").map_err(db_err)?,
            assigned_vehicle_id: r.try_get("assigned_vehicle_id").map_err(db_err)?,
            status: DriverStatus::parse(&st_str)
                .ok_or_else(|| AppError::Internal(format!("invalid driver status: {st_str}")))?,
            created_at: r.try_get("created_at").map_err(db_err)?,
            updated_at: r.try_get("updated_at").map_err(db_err)?,
        })
    }
}

#[async_trait]
impl DriverRepo for PgDriverRepo {
    async fn create(&self, i: CreateDriverInput) -> Result<Driver, AppError> {
        let id = Uuid::new_v4();
        let row = sqlx::query(
            "INSERT INTO drivers (id, user_id, full_name, phone_wa, sim_type, sim_expiry, assigned_vehicle_id)
             VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *",
        )
        .bind(id)
        .bind(i.user_id)
        .bind(i.full_name.trim())
        .bind(i.phone_wa.trim())
        .bind(i.sim_type.as_str())
        .bind(i.sim_expiry)
        .bind(i.assigned_vehicle_id)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_driver(row)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Driver>, AppError> {
        let row = sqlx::query("SELECT * FROM drivers WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?;
        row.map(Self::row_to_driver).transpose()
    }

    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Driver>, AppError> {
        let row = sqlx::query("SELECT * FROM drivers WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?;
        row.map(Self::row_to_driver).transpose()
    }

    async fn list(
        &self,
        search: Option<&str>,
        status: Option<DriverStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Driver>, AppError> {
        let pattern = search.map(|s| format!("%{}%", s.trim()));
        let rows = sqlx::query(
            "SELECT * FROM drivers
             WHERE ($1::text IS NULL OR full_name ILIKE $1 OR phone_wa ILIKE $1)
               AND ($2::text IS NULL OR status = $2)
             ORDER BY created_at DESC LIMIT $3 OFFSET $4",
        )
        .bind(pattern)
        .bind(status.map(|s| s.as_str()))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_driver).collect()
    }

    async fn update_status(&self, id: Uuid, status: DriverStatus) -> Result<Driver, AppError> {
        let row = sqlx::query(
            "UPDATE drivers SET status = $2, updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(status.as_str())
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_driver(row)
    }

    async fn list_all(&self) -> Result<Vec<Driver>, AppError> {
        let rows = sqlx::query("SELECT * FROM drivers ORDER BY full_name ASC")
            .fetch_all(&self.pool)
            .await
            .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_driver).collect()
    }

    async fn update(&self, id: Uuid, i: UpdateDriverInput) -> Result<Driver, AppError> {
        let row = sqlx::query(
            "UPDATE drivers SET user_id = $2, full_name = $3, phone_wa = $4, sim_type = $5, sim_expiry = $6,
                assigned_vehicle_id = $7, status = $8, updated_at = NOW()
             WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(i.user_id)
        .bind(i.full_name.trim())
        .bind(i.phone_wa.trim())
        .bind(i.sim_type.as_str())
        .bind(i.sim_expiry)
        .bind(i.assigned_vehicle_id)
        .bind(i.status.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        row.map(Self::row_to_driver)
            .transpose()?
            .ok_or_else(|| AppError::NotFound("Driver not found".to_string()))
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let res = sqlx::query("DELETE FROM drivers WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        if res.rows_affected() == 0 {
            return Err(AppError::NotFound("Driver not found".to_string()));
        }
        Ok(())
    }
}

// ─── PgTripRepo ───────────────────────────────────────────────────────────────

pub struct PgTripRepo {
    pool: PgPool,
}

impl PgTripRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn row_to_trip(r: sqlx::postgres::PgRow) -> Result<Trip, AppError> {
        let st_str: String = r.try_get("status").map_err(db_err)?;
        Ok(Trip {
            id: r.try_get("id").map_err(db_err)?,
            vehicle_id: r.try_get("vehicle_id").map_err(db_err)?,
            driver_id: r.try_get("driver_id").map_err(db_err)?,
            origin: r.try_get("origin").map_err(db_err)?,
            destination: r.try_get("destination").map_err(db_err)?,
            cargo_notes: r.try_get("cargo_notes").map_err(db_err)?,
            scheduled_departure: r.try_get("scheduled_departure").map_err(db_err)?,
            started_at: r.try_get("started_at").map_err(db_err)?,
            completed_at: r.try_get("completed_at").map_err(db_err)?,
            start_odometer_km: r.try_get("start_odometer_km").map_err(db_err)?,
            end_odometer_km: r.try_get("end_odometer_km").map_err(db_err)?,
            distance_km: r.try_get("distance_km").map_err(db_err)?,
            status: TripStatus::parse(&st_str)
                .ok_or_else(|| AppError::Internal(format!("invalid trip status: {st_str}")))?,
            created_by: r.try_get("created_by").map_err(db_err)?,
            created_at: r.try_get("created_at").map_err(db_err)?,
            updated_at: r.try_get("updated_at").map_err(db_err)?,
        })
    }
}

#[async_trait]
impl TripRepo for PgTripRepo {
    async fn create(&self, i: CreateTripInput) -> Result<Trip, AppError> {
        let id = Uuid::new_v4();
        let row = sqlx::query(
            "INSERT INTO trips (id, vehicle_id, driver_id, origin, destination, cargo_notes, scheduled_departure, created_by)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING *",
        )
        .bind(id)
        .bind(i.vehicle_id)
        .bind(i.driver_id)
        .bind(i.origin.trim())
        .bind(i.destination.trim())
        .bind(i.cargo_notes.trim())
        .bind(i.scheduled_departure)
        .bind(i.created_by)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_trip(row)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Trip>, AppError> {
        let row = sqlx::query("SELECT * FROM trips WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_err)?;
        row.map(Self::row_to_trip).transpose()
    }

    async fn has_active_trip_for_vehicle(&self, vehicle_id: Uuid) -> Result<bool, AppError> {
        let row = sqlx::query(
            "SELECT EXISTS(SELECT 1 FROM trips WHERE vehicle_id = $1 AND status IN ('scheduled','in_progress')) AS active",
        )
        .bind(vehicle_id)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        row.try_get("active").map_err(db_err)
    }

    async fn has_active_trip_for_driver(&self, driver_id: Uuid) -> Result<bool, AppError> {
        let row = sqlx::query(
            "SELECT EXISTS(SELECT 1 FROM trips WHERE driver_id = $1 AND status IN ('scheduled','in_progress')) AS active",
        )
        .bind(driver_id)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        row.try_get("active").map_err(db_err)
    }

    async fn list(
        &self,
        status: Option<TripStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Trip>, AppError> {
        let rows = sqlx::query(
            "SELECT * FROM trips WHERE ($1::text IS NULL OR status = $1) ORDER BY scheduled_departure DESC LIMIT $2 OFFSET $3",
        )
        .bind(status.map(|s| s.as_str()))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_trip).collect()
    }

    async fn list_by_driver(
        &self,
        driver_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Trip>, AppError> {
        let rows = sqlx::query(
            "SELECT * FROM trips WHERE driver_id = $1 ORDER BY scheduled_departure DESC LIMIT $2 OFFSET $3",
        )
        .bind(driver_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_trip).collect()
    }

    async fn mark_started(&self, id: Uuid, start_odometer_km: i64) -> Result<Trip, AppError> {
        let row = sqlx::query(
            "UPDATE trips SET status = 'in_progress', started_at = NOW(), start_odometer_km = $2, updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(start_odometer_km)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_trip(row)
    }

    async fn mark_completed(
        &self,
        id: Uuid,
        end_odometer_km: i64,
        distance_km: i64,
    ) -> Result<Trip, AppError> {
        let row = sqlx::query(
            "UPDATE trips SET status = 'completed', completed_at = NOW(), end_odometer_km = $2, distance_km = $3, updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(end_odometer_km)
        .bind(distance_km)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_trip(row)
    }

    async fn mark_cancelled(&self, id: Uuid) -> Result<Trip, AppError> {
        let row = sqlx::query(
            "UPDATE trips SET status = 'cancelled', updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_trip(row)
    }
}

// ─── PgMaintenanceRepo ────────────────────────────────────────────────────────

pub struct PgMaintenanceRepo {
    pool: PgPool,
}

impl PgMaintenanceRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn row_to_log(r: sqlx::postgres::PgRow) -> Result<ServiceLog, AppError> {
        let st_str: String = r.try_get("service_type").map_err(db_err)?;
        Ok(ServiceLog {
            id: r.try_get("id").map_err(db_err)?,
            vehicle_id: r.try_get("vehicle_id").map_err(db_err)?,
            service_date: r.try_get("service_date").map_err(db_err)?,
            workshop_name: r.try_get("workshop_name").map_err(db_err)?,
            service_type: ServiceType::parse(&st_str)
                .ok_or_else(|| AppError::Internal(format!("invalid service_type: {st_str}")))?,
            odometer_km: r.try_get("odometer_km").map_err(db_err)?,
            cost_rp: r.try_get("cost_rp").map_err(db_err)?,
            next_service_km: r.try_get("next_service_km").map_err(db_err)?,
            next_service_date: r.try_get("next_service_date").map_err(db_err)?,
            notes: r.try_get("notes").map_err(db_err)?,
            receipt_url: r.try_get("receipt_url").map_err(db_err)?,
            created_by: r.try_get("created_by").map_err(db_err)?,
            created_at: r.try_get("created_at").map_err(db_err)?,
        })
    }
}

#[async_trait]
impl MaintenanceRepo for PgMaintenanceRepo {
    async fn create(&self, i: CreateServiceLogInput) -> Result<ServiceLog, AppError> {
        let id = Uuid::new_v4();
        let row = sqlx::query(
            "INSERT INTO service_logs (id, vehicle_id, service_date, workshop_name, service_type, odometer_km, cost_rp, next_service_km, next_service_date, notes, receipt_url, created_by)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) RETURNING *",
        )
        .bind(id)
        .bind(i.vehicle_id)
        .bind(i.service_date)
        .bind(i.workshop_name.trim())
        .bind(i.service_type.as_str())
        .bind(i.odometer_km)
        .bind(i.cost_rp)
        .bind(i.next_service_km)
        .bind(i.next_service_date)
        .bind(i.notes.trim())
        .bind(i.receipt_url)
        .bind(i.created_by)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_log(row)
    }

    async fn list(
        &self,
        vehicle_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ServiceLog>, AppError> {
        let rows = sqlx::query(
            "SELECT * FROM service_logs WHERE ($1::uuid IS NULL OR vehicle_id = $1) ORDER BY service_date DESC LIMIT $2 OFFSET $3",
        )
        .bind(vehicle_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_log).collect()
    }

    async fn sum_costs_by_type(&self) -> Result<(i64, i64), AppError> {
        let row = sqlx::query(
            "SELECT
                COALESCE(SUM(CASE WHEN service_type <> 'tax_kir' THEN cost_rp ELSE 0 END), 0)::bigint AS maint,
                COALESCE(SUM(CASE WHEN service_type = 'tax_kir' THEN cost_rp ELSE 0 END), 0)::bigint AS tax_kir
             FROM service_logs",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Ok((
            row.try_get("maint").map_err(db_err)?,
            row.try_get("tax_kir").map_err(db_err)?,
        ))
    }
}

// ─── PgFuelRepo ───────────────────────────────────────────────────────────────

pub struct PgFuelRepo {
    pool: PgPool,
}

impl PgFuelRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn row_to_fuel(r: sqlx::postgres::PgRow) -> Result<FuelLog, AppError> {
        let ft_str: String = r.try_get("fuel_type").map_err(db_err)?;
        Ok(FuelLog {
            id: r.try_get("id").map_err(db_err)?,
            vehicle_id: r.try_get("vehicle_id").map_err(db_err)?,
            driver_id: r.try_get("driver_id").map_err(db_err)?,
            trip_id: r.try_get("trip_id").map_err(db_err)?,
            logged_at: r.try_get("logged_at").map_err(db_err)?,
            fuel_type: FuelType::parse(&ft_str)
                .ok_or_else(|| AppError::Internal(format!("invalid fuel_type: {ft_str}")))?,
            liters: r.try_get("liters").map_err(db_err)?,
            total_cost_rp: r.try_get("total_cost_rp").map_err(db_err)?,
            odometer_km: r.try_get("odometer_km").map_err(db_err)?,
            receipt_url: r.try_get("receipt_url").map_err(db_err)?,
            created_by: r.try_get("created_by").map_err(db_err)?,
            created_at: r.try_get("created_at").map_err(db_err)?,
        })
    }
}

#[async_trait]
impl FuelRepo for PgFuelRepo {
    async fn create(&self, i: CreateFuelLogInput) -> Result<FuelLog, AppError> {
        let id = Uuid::new_v4();
        let row = sqlx::query(
            "INSERT INTO fuel_logs (id, vehicle_id, driver_id, trip_id, fuel_type, liters, total_cost_rp, odometer_km, receipt_url, created_by)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING *",
        )
        .bind(id)
        .bind(i.vehicle_id)
        .bind(i.driver_id)
        .bind(i.trip_id)
        .bind(i.fuel_type.as_str())
        .bind(i.liters)
        .bind(i.total_cost_rp)
        .bind(i.odometer_km)
        .bind(i.receipt_url)
        .bind(i.created_by)
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Self::row_to_fuel(row)
    }

    async fn list(
        &self,
        vehicle_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FuelLog>, AppError> {
        let rows = sqlx::query(
            "SELECT * FROM fuel_logs WHERE ($1::uuid IS NULL OR vehicle_id = $1) ORDER BY logged_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(vehicle_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_fuel).collect()
    }

    async fn list_by_driver(
        &self,
        driver_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FuelLog>, AppError> {
        let rows = sqlx::query(
            "SELECT * FROM fuel_logs WHERE driver_id = $1 ORDER BY logged_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(driver_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.into_iter().map(Self::row_to_fuel).collect()
    }

    async fn totals(&self) -> Result<(f64, i64), AppError> {
        let row = sqlx::query(
            "SELECT COALESCE(SUM(liters), 0.0)::double precision AS liters, COALESCE(SUM(total_cost_rp), 0)::bigint AS cost FROM fuel_logs",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Ok((
            row.try_get("liters").map_err(db_err)?,
            row.try_get("cost").map_err(db_err)?,
        ))
    }
}
