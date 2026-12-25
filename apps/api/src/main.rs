mod adapters;
mod config;
mod domain;
mod error;
mod ports;
mod services;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::adapters::http::{build_router, limiter::LoginLimiter, AppState};
use crate::adapters::nats::NatsEventBroker;
use crate::adapters::postgres::fleet::{
    PgDriverRepo, PgFuelRepo, PgMaintenanceRepo, PgTripRepo, PgVehicleRepo,
};
use crate::adapters::postgres::{PgAuditRepo, PgUserRepo};
use crate::config::AppConfig;
use crate::services::auth_service::AuthService;
use crate::services::fleet_service::FleetService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "fleet_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = AppConfig::from_env()?;
    tracing::info!(bind = %cfg.bind_addr, upload_dir = %cfg.upload_dir, "starting fleet-api");

    let pool = PgPoolOptions::new()
        .max_connections(30)
        .connect(&cfg.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let broker = Arc::new(NatsEventBroker::connect(&cfg.nats_url).await?);
    let nats = broker.client();
    let user_repo = Arc::new(PgUserRepo::new(pool.clone()));
    let audit_repo = Arc::new(PgAuditRepo::new(pool.clone()));
    let auth = Arc::new(AuthService::new(
        user_repo,
        audit_repo.clone(),
        cfg.jwt_secret,
        cfg.admin_bootstrap_token,
    ));

    let fleet = Arc::new(FleetService::new(
        Arc::new(PgVehicleRepo::new(pool.clone())),
        Arc::new(PgDriverRepo::new(pool.clone())),
        Arc::new(PgTripRepo::new(pool.clone())),
        Arc::new(PgMaintenanceRepo::new(pool.clone())),
        Arc::new(PgFuelRepo::new(pool.clone())),
        audit_repo,
        broker.clone(),
    ));

    let state = AppState {
        pool,
        broker,
        nats,
        auth,
        fleet,
        limiter: Arc::new(LoginLimiter::new(
            cfg.login_rate_limit,
            Duration::from_secs(60),
        )),
        upload_dir: cfg.upload_dir.clone(),
        max_upload_bytes: cfg.max_upload_bytes,
    };
    let app = build_router(state, cfg.max_upload_bytes);

    let listener = tokio::net::TcpListener::bind(&cfg.bind_addr).await?;
    tracing::info!(addr = %cfg.bind_addr, "fleet-api listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
