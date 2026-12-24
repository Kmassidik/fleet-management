mod adapters;
mod config;
mod domain;
mod error;
mod ports;
mod services;

use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::adapters::http::{build_router, AppState};
use crate::adapters::nats::NatsEventBroker;
use crate::adapters::postgres::{PgAuditRepo, PgUserRepo};
use crate::config::AppConfig;
use crate::services::auth_service::AuthService;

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
    tracing::info!(bind = %cfg.bind_addr, "starting fleet-api");

    let pool = PgPoolOptions::new()
        .max_connections(30)
        .connect(&cfg.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let broker = Arc::new(NatsEventBroker::connect(&cfg.nats_url).await?);
    let user_repo = Arc::new(PgUserRepo::new(pool.clone()));
    let audit_repo = Arc::new(PgAuditRepo::new(pool.clone()));
    let auth = Arc::new(AuthService::new(
        user_repo,
        audit_repo,
        cfg.jwt_secret,
        cfg.admin_bootstrap_token,
    ));

    let state = AppState { pool, broker, auth };
    let app = build_router(state, cfg.max_upload_bytes);

    let listener = tokio::net::TcpListener::bind(&cfg.bind_addr).await?;
    tracing::info!(addr = %cfg.bind_addr, "fleet-api listening");
    axum::serve(listener, app).await?;
    Ok(())
}
