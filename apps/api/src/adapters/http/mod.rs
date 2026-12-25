pub mod extra;
pub mod limiter;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    extract::{ConnectInfo, DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower_http::{cors::CorsLayer, limit::RequestBodyLimitLayer, trace::TraceLayer};
use uuid::Uuid;

use crate::domain::auth::Role;
use crate::domain::fleet::{
    DriverStatus, FuelType, ServiceType, SimType, TripStatus, VehicleStatus, VehicleType,
};
use crate::error::AppError;
use crate::ports::{
    CreateDriverInput, CreateFuelLogInput, CreateServiceLogInput, CreateTripInput,
    CreateVehicleInput, EventBroker,
};
use crate::services::auth_service::{AuthService, Claims};
use crate::services::fleet_service::FleetService;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub broker: Arc<dyn EventBroker>,
    pub nats: async_nats::Client,
    pub auth: Arc<AuthService>,
    pub fleet: Arc<FleetService>,
    pub limiter: Arc<limiter::LoginLimiter>,
    pub upload_dir: String,
    pub max_upload_bytes: usize,
}

#[derive(Deserialize)]
struct BootstrapReq {
    bootstrap_token: String,
    email: String,
    full_name: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginReq {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct CreateUserReq {
    email: String,
    full_name: String,
    password: String,
    role: Role,
}

#[derive(Deserialize)]
struct PageQuery {
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
struct VehicleQuery {
    search: Option<String>,
    status: Option<VehicleStatus>,
    vehicle_type: Option<VehicleType>,
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
struct DriverQuery {
    search: Option<String>,
    status: Option<DriverStatus>,
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
struct TripQuery {
    status: Option<TripStatus>,
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
struct VehicleFilterQuery {
    vehicle_id: Option<Uuid>,
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
struct CreateVehicleReq {
    plate_number: String,
    brand: String,
    model: String,
    year: i32,
    vehicle_type: VehicleType,
    odometer_km: i64,
    stnk_annual_expiry: Option<NaiveDate>,
    stnk_5year_expiry: Option<NaiveDate>,
    kir_expiry: Option<NaiveDate>,
    insurance_expiry: Option<NaiveDate>,
}

#[derive(Deserialize)]
struct CreateDriverReq {
    user_id: Option<Uuid>,
    full_name: String,
    phone_wa: String,
    sim_type: SimType,
    sim_expiry: NaiveDate,
    assigned_vehicle_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct CreateTripReq {
    vehicle_id: Uuid,
    driver_id: Uuid,
    origin: String,
    destination: String,
    cargo_notes: Option<String>,
    scheduled_departure: DateTime<Utc>,
}

#[derive(Deserialize)]
struct OdometerReq {
    odometer_km: i64,
}

#[derive(Deserialize)]
struct CreateServiceReq {
    vehicle_id: Uuid,
    service_date: NaiveDate,
    workshop_name: String,
    service_type: ServiceType,
    odometer_km: i64,
    cost_rp: i64,
    next_service_km: Option<i64>,
    next_service_date: Option<NaiveDate>,
    notes: Option<String>,
    receipt_url: Option<String>,
}

#[derive(Deserialize)]
struct CreateFuelReq {
    vehicle_id: Uuid,
    driver_id: Option<Uuid>,
    trip_id: Option<Uuid>,
    fuel_type: FuelType,
    liters: f64,
    total_cost_rp: i64,
    odometer_km: i64,
    receipt_url: Option<String>,
}

fn extract_claims(state: &AppState, headers: &HeaderMap) -> Result<Claims, AppError> {
    let auth_header = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized("Expected Bearer token".to_string()))?;

    state.auth.verify_token(token)
}

fn require_staff(claims: &Claims) -> Result<(), AppError> {
    if claims.role.can_dispatch() {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Dispatcher or Admin role required".to_string(),
        ))
    }
}

// ─── Driver self-service ──────────────────────────────────────────────────────

async fn me_driver(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let (driver, vehicle) = state.fleet.my_profile(&claims).await?;
    Ok(Json(json!({ "driver": driver, "vehicle": vehicle })))
}

async fn me_trips(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PageQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let (trips, vehicles) = state
        .fleet
        .my_trips(&claims, q.limit.unwrap_or(50), q.offset.unwrap_or(0))
        .await?;
    Ok(Json(json!({ "trips": trips, "vehicles": vehicles })))
}

async fn me_fuel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PageQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let logs = state
        .fleet
        .my_fuel(&claims, q.limit.unwrap_or(50), q.offset.unwrap_or(0))
        .await?;
    Ok(Json(json!({ "fuel_logs": logs })))
}

async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await
        .map_err(|e| AppError::Internal(format!("db health failed: {e}")))?;
    state.broker.health_check().await?;

    Ok(Json(json!({
        "status": "ok",
        "service": "fleet-api",
        "postgres": "up",
        "nats": "up"
    })))
}

async fn iot_status() -> Json<Value> {
    Json(json!({
        "status": "coming_soon",
        "hardware": "LilyGO TTGO T-A7670G R2",
        "subject_prefix": "fleet.gps.<device_id>"
    }))
}

async fn bootstrap(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(req): Json<BootstrapReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if !state.limiter.check(addr.ip()) {
        return Err(AppError::TooManyRequests);
    }
    let (user, token) = state
        .auth
        .bootstrap_admin(&req.bootstrap_token, &req.email, &req.full_name, &req.password)
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "user": user, "token": token }))))
}

async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(req): Json<LoginReq>,
) -> Result<Json<Value>, AppError> {
    if !state.limiter.check(addr.ip()) {
        return Err(AppError::TooManyRequests);
    }
    let (user, token) = state.auth.login(&req.email, &req.password).await?;
    Ok(Json(json!({ "user": user, "token": token })))
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let user = state.auth.get_me(&claims).await?;
    Ok(Json(json!({ "user": user })))
}

async fn admin_create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateUserReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let claims = extract_claims(&state, &headers)?;
    let user = state
        .auth
        .create_user(&claims, &req.email, &req.full_name, &req.password, req.role)
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "user": user }))))
}

async fn admin_list_users(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PageQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let users = state
        .auth
        .list_users(&claims, q.limit.unwrap_or(20), q.offset.unwrap_or(0))
        .await?;
    Ok(Json(json!({ "users": users })))
}

async fn admin_list_audits(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PageQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let logs = state
        .auth
        .list_audits(&claims, q.limit.unwrap_or(50), q.offset.unwrap_or(0))
        .await?;
    Ok(Json(json!({ "audit_logs": logs })))
}

// ─── Phase 3 Handlers ─────────────────────────────────────────────────────────

async fn create_vehicle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateVehicleReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let claims = extract_claims(&state, &headers)?;
    let v = state
        .fleet
        .create_vehicle(
            &claims,
            CreateVehicleInput {
                plate_number: req.plate_number,
                brand: req.brand,
                model: req.model,
                year: req.year,
                vehicle_type: req.vehicle_type,
                odometer_km: req.odometer_km,
                stnk_annual_expiry: req.stnk_annual_expiry,
                stnk_5year_expiry: req.stnk_5year_expiry,
                kir_expiry: req.kir_expiry,
                insurance_expiry: req.insurance_expiry,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "vehicle": v }))))
}

async fn list_vehicles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<VehicleQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    let items = state
        .fleet
        .list_vehicles(
            q.search.as_deref(),
            q.status,
            q.vehicle_type,
            q.limit.unwrap_or(20),
            q.offset.unwrap_or(0),
        )
        .await?;
    Ok(Json(json!({ "vehicles": items })))
}

async fn create_driver(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateDriverReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let claims = extract_claims(&state, &headers)?;
    let d = state
        .fleet
        .create_driver(
            &claims,
            CreateDriverInput {
                user_id: req.user_id,
                full_name: req.full_name,
                phone_wa: req.phone_wa,
                sim_type: req.sim_type,
                sim_expiry: req.sim_expiry,
                assigned_vehicle_id: req.assigned_vehicle_id,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "driver": d }))))
}

async fn list_drivers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<DriverQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    let items = state
        .fleet
        .list_drivers(
            q.search.as_deref(),
            q.status,
            q.limit.unwrap_or(20),
            q.offset.unwrap_or(0),
        )
        .await?;
    Ok(Json(json!({ "drivers": items })))
}

async fn create_trip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateTripReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let claims = extract_claims(&state, &headers)?;
    let t = state
        .fleet
        .create_trip(
            &claims,
            CreateTripInput {
                vehicle_id: req.vehicle_id,
                driver_id: req.driver_id,
                origin: req.origin,
                destination: req.destination,
                cargo_notes: req.cargo_notes.unwrap_or_default(),
                scheduled_departure: req.scheduled_departure,
                created_by: None,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "trip": t }))))
}

async fn list_trips(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TripQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    let items = state
        .fleet
        .list_trips(q.status, q.limit.unwrap_or(20), q.offset.unwrap_or(0))
        .await?;
    Ok(Json(json!({ "trips": items })))
}

async fn start_trip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<OdometerReq>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let t = state.fleet.start_trip(&claims, id, req.odometer_km).await?;
    Ok(Json(json!({ "trip": t })))
}

async fn complete_trip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<OdometerReq>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let t = state.fleet.complete_trip(&claims, id, req.odometer_km).await?;
    Ok(Json(json!({ "trip": t })))
}

async fn cancel_trip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let t = state.fleet.cancel_trip(&claims, id).await?;
    Ok(Json(json!({ "trip": t })))
}

async fn live_board(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    Ok(Json(state.fleet.live_board().await?))
}

async fn create_maintenance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateServiceReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let claims = extract_claims(&state, &headers)?;
    let log = state
        .fleet
        .create_service_log(
            &claims,
            CreateServiceLogInput {
                vehicle_id: req.vehicle_id,
                service_date: req.service_date,
                workshop_name: req.workshop_name,
                service_type: req.service_type,
                odometer_km: req.odometer_km,
                cost_rp: req.cost_rp,
                next_service_km: req.next_service_km,
                next_service_date: req.next_service_date,
                notes: req.notes.unwrap_or_default(),
                receipt_url: req.receipt_url,
                created_by: None,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "service_log": log }))))
}

async fn list_maintenance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<VehicleFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    let items = state
        .fleet
        .list_service_logs(q.vehicle_id, q.limit.unwrap_or(20), q.offset.unwrap_or(0))
        .await?;
    Ok(Json(json!({ "service_logs": items })))
}

async fn compliance_alerts(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    Ok(Json(state.fleet.compliance_alerts().await?))
}

async fn create_fuel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateFuelReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let claims = extract_claims(&state, &headers)?;
    let log = state
        .fleet
        .create_fuel_log(
            &claims,
            CreateFuelLogInput {
                vehicle_id: req.vehicle_id,
                driver_id: req.driver_id,
                trip_id: req.trip_id,
                fuel_type: req.fuel_type,
                liters: req.liters,
                total_cost_rp: req.total_cost_rp,
                odometer_km: req.odometer_km,
                receipt_url: req.receipt_url,
                created_by: None,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "fuel_log": log }))))
}

async fn list_fuel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<VehicleFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    let items = state
        .fleet
        .list_fuel_logs(q.vehicle_id, q.limit.unwrap_or(20), q.offset.unwrap_or(0))
        .await?;
    Ok(Json(json!({ "fuel_logs": items })))
}

async fn cost_analytics(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    Ok(Json(state.fleet.cost_analytics(&claims).await?))
}

pub fn build_router(state: AppState, max_body_bytes: usize) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/iot/status", get(iot_status))
        .route("/api/auth/bootstrap", post(bootstrap))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
        .route("/api/me/driver", get(me_driver))
        .route("/api/me/trips", get(me_trips))
        .route("/api/me/fuel", get(me_fuel))
        .route("/api/admin/users", get(admin_list_users).post(admin_create_user))
        .route("/api/admin/audit-logs", get(admin_list_audits))
        .route("/api/vehicles", get(list_vehicles).post(create_vehicle))
        .route(
            "/api/vehicles/{id}",
            get(extra::get_vehicle)
                .patch(extra::update_vehicle)
                .delete(extra::delete_vehicle),
        )
        .route("/api/drivers", get(list_drivers).post(create_driver))
        .route(
            "/api/drivers/{id}",
            axum::routing::patch(extra::update_driver).delete(extra::delete_driver),
        )
        .route("/api/trips", get(list_trips).post(create_trip))
        .route("/api/trips/{id}/start", post(start_trip))
        .route("/api/trips/{id}/complete", post(complete_trip))
        .route("/api/trips/{id}/cancel", post(cancel_trip))
        .route("/api/board/live", get(live_board))
        .route("/api/maintenance", get(list_maintenance).post(create_maintenance))
        .route("/api/compliance/alerts", get(compliance_alerts))
        .route("/api/fuel", get(list_fuel).post(create_fuel))
        .route("/api/analytics/costs", get(cost_analytics))
        .route("/api/analytics/export.csv", get(extra::export_csv))
        .route("/api/uploads", post(extra::upload))
        .route("/api/uploads/{name}", get(extra::serve_upload))
        .route("/api/live/stream", get(extra::live_stream))
        .layer(DefaultBodyLimit::max(max_body_bytes + 64 * 1024))
        .layer(RequestBodyLimitLayer::new(max_body_bytes + 64 * 1024))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
