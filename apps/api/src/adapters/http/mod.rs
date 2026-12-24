use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower_http::{cors::CorsLayer, limit::RequestBodyLimitLayer, trace::TraceLayer};

use crate::domain::auth::Role;
use crate::error::AppError;
use crate::ports::EventBroker;
use crate::services::auth_service::{AuthService, Claims};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub broker: Arc<dyn EventBroker>,
    pub auth: Arc<AuthService>,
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
    Json(req): Json<BootstrapReq>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let (user, token) = state
        .auth
        .bootstrap_admin(&req.bootstrap_token, &req.email, &req.full_name, &req.password)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "user": user, "token": token })),
    ))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginReq>,
) -> Result<Json<Value>, AppError> {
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

pub fn build_router(state: AppState, max_body_bytes: usize) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/iot/status", get(iot_status))
        .route("/api/auth/bootstrap", post(bootstrap))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
        .route("/api/admin/users", get(admin_list_users).post(admin_create_user))
        .route("/api/admin/audit-logs", get(admin_list_audits))
        .layer(RequestBodyLimitLayer::new(max_body_bytes))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
