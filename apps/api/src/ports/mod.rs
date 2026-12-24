use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::auth::{AuditEntry, Role, User};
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
pub trait TelemetryDecoder: Send + Sync {
    fn hardware_name(&self) -> &'static str;
}
