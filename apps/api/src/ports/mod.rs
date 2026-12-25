use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::domain::auth::{AuditEntry, Role, User};
use crate::domain::fleet::{
    Driver, DriverStatus, FuelLog, FuelType, ServiceLog, ServiceType, SimType, Trip, TripStatus,
    Vehicle, VehicleStatus, VehicleType,
};
use crate::error::AppError;

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn count_users(&self) -> Result<i64, AppError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError>;
    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<User>, AppError>;
    async fn create(
        &self,
        email: &str,
        full_name: &str,
        password_hash: &str,
        role: Role,
    ) -> Result<User, AppError>;
}

#[async_trait]
pub trait AuditRepo: Send + Sync {
    async fn record(&self, entry: &AuditEntry) -> Result<(), AppError>;
    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<AuditEntry>, AppError>;
}

#[async_trait]
pub trait EventBroker: Send + Sync {
    async fn publish(&self, subject: &str, payload: &[u8]) -> Result<(), AppError>;
    async fn health_check(&self) -> Result<(), AppError>;
}

/// Open/Closed trait for future hardware GPS trackers (Phase 7: LilyGO TTGO T-A7670G R2)
#[allow(dead_code)]
pub trait TelemetryDecoder: Send + Sync {
    fn hardware_name(&self) -> &'static str;
}

#[derive(Debug, Clone)]
pub struct CreateVehicleInput {
    pub plate_number: String,
    pub brand: String,
    pub model: String,
    pub year: i32,
    pub vehicle_type: VehicleType,
    pub odometer_km: i64,
    pub stnk_annual_expiry: Option<NaiveDate>,
    pub stnk_5year_expiry: Option<NaiveDate>,
    pub kir_expiry: Option<NaiveDate>,
    pub insurance_expiry: Option<NaiveDate>,
}

#[async_trait]
pub trait VehicleRepo: Send + Sync {
    async fn create(&self, input: CreateVehicleInput) -> Result<Vehicle, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Vehicle>, AppError>;
    async fn list(
        &self,
        search: Option<&str>,
        status: Option<VehicleStatus>,
        vehicle_type: Option<VehicleType>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Vehicle>, AppError>;
    async fn update_status_and_odometer(
        &self,
        id: Uuid,
        status: VehicleStatus,
        odometer_km: Option<i64>,
    ) -> Result<Vehicle, AppError>;
    async fn list_all(&self) -> Result<Vec<Vehicle>, AppError>;
    async fn update(&self, id: Uuid, input: UpdateVehicleInput) -> Result<Vehicle, AppError>;
    /// Deletes only when the vehicle has no fuel/service history. Returns `false` if blocked.
    async fn delete_if_unused(&self, id: Uuid) -> Result<bool, AppError>;
}

#[derive(Debug, Clone)]
pub struct UpdateVehicleInput {
    pub plate_number: String,
    pub brand: String,
    pub model: String,
    pub year: i32,
    pub vehicle_type: VehicleType,
    pub odometer_km: i64,
    pub status: VehicleStatus,
    pub stnk_annual_expiry: Option<NaiveDate>,
    pub stnk_5year_expiry: Option<NaiveDate>,
    pub kir_expiry: Option<NaiveDate>,
    pub insurance_expiry: Option<NaiveDate>,
}

#[derive(Debug, Clone)]
pub struct UpdateDriverInput {
    pub user_id: Option<Uuid>,
    pub full_name: String,
    pub phone_wa: String,
    pub sim_type: SimType,
    pub sim_expiry: NaiveDate,
    pub assigned_vehicle_id: Option<Uuid>,
    pub status: DriverStatus,
}

#[derive(Debug, Clone)]
pub struct CreateDriverInput {
    pub user_id: Option<Uuid>,
    pub full_name: String,
    pub phone_wa: String,
    pub sim_type: SimType,
    pub sim_expiry: NaiveDate,
    pub assigned_vehicle_id: Option<Uuid>,
}

#[async_trait]
pub trait DriverRepo: Send + Sync {
    async fn create(&self, input: CreateDriverInput) -> Result<Driver, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Driver>, AppError>;
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Driver>, AppError>;
    async fn list(
        &self,
        search: Option<&str>,
        status: Option<DriverStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Driver>, AppError>;
    async fn update_status(&self, id: Uuid, status: DriverStatus) -> Result<Driver, AppError>;
    async fn list_all(&self) -> Result<Vec<Driver>, AppError>;
    async fn update(&self, id: Uuid, input: UpdateDriverInput) -> Result<Driver, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}

#[derive(Debug, Clone)]
pub struct CreateTripInput {
    pub vehicle_id: Uuid,
    pub driver_id: Uuid,
    pub origin: String,
    pub destination: String,
    pub cargo_notes: String,
    pub scheduled_departure: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

#[async_trait]
pub trait TripRepo: Send + Sync {
    async fn create(&self, input: CreateTripInput) -> Result<Trip, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Trip>, AppError>;
    async fn has_active_trip_for_vehicle(&self, vehicle_id: Uuid) -> Result<bool, AppError>;
    async fn has_active_trip_for_driver(&self, driver_id: Uuid) -> Result<bool, AppError>;
    async fn list_by_driver(
        &self,
        driver_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Trip>, AppError>;
    async fn list(
        &self,
        status: Option<TripStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Trip>, AppError>;
    async fn mark_started(&self, id: Uuid, start_odometer_km: i64) -> Result<Trip, AppError>;
    async fn mark_completed(
        &self,
        id: Uuid,
        end_odometer_km: i64,
        distance_km: i64,
    ) -> Result<Trip, AppError>;
    async fn mark_cancelled(&self, id: Uuid) -> Result<Trip, AppError>;
}

#[derive(Debug, Clone)]
pub struct CreateServiceLogInput {
    pub vehicle_id: Uuid,
    pub service_date: NaiveDate,
    pub workshop_name: String,
    pub service_type: ServiceType,
    pub odometer_km: i64,
    pub cost_rp: i64,
    pub next_service_km: Option<i64>,
    pub next_service_date: Option<NaiveDate>,
    pub notes: String,
    pub receipt_url: Option<String>,
    pub created_by: Option<Uuid>,
}

#[async_trait]
pub trait MaintenanceRepo: Send + Sync {
    async fn create(&self, input: CreateServiceLogInput) -> Result<ServiceLog, AppError>;
    async fn list(
        &self,
        vehicle_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ServiceLog>, AppError>;
    async fn sum_costs_by_type(&self) -> Result<(i64, i64), AppError>;
}

#[derive(Debug, Clone)]
pub struct CreateFuelLogInput {
    pub vehicle_id: Uuid,
    pub driver_id: Option<Uuid>,
    pub trip_id: Option<Uuid>,
    pub fuel_type: FuelType,
    pub liters: f64,
    pub total_cost_rp: i64,
    pub odometer_km: i64,
    pub receipt_url: Option<String>,
    pub created_by: Option<Uuid>,
}

#[async_trait]
pub trait FuelRepo: Send + Sync {
    async fn create(&self, input: CreateFuelLogInput) -> Result<FuelLog, AppError>;
    async fn list(
        &self,
        vehicle_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FuelLog>, AppError>;
    async fn totals(&self) -> Result<(f64, i64), AppError>;
    async fn list_by_driver(
        &self,
        driver_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FuelLog>, AppError>;
}
