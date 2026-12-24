pub mod fleet;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::domain::auth::{AuditEntry, Role, User};
use crate::error::AppError;
use crate::ports::{AuditRepo, UserRepo};

pub struct PgUserRepo {
    pool: PgPool,
}

impl PgUserRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn row_to_user(row: sqlx::postgres::PgRow) -> Result<User, AppError> {
        let role_str: String = row.try_get("role").map_err(|e| AppError::Internal(e.to_string()))?;
        let role = Role::parse(&role_str)
            .ok_or_else(|| AppError::Internal(format!("unknown role in db: {role_str}")))?;
        Ok(User {
            id: row.try_get("id").map_err(|e| AppError::Internal(e.to_string()))?,
            email: row.try_get("email").map_err(|e| AppError::Internal(e.to_string()))?,
            full_name: row.try_get("full_name").map_err(|e| AppError::Internal(e.to_string()))?,
            password_hash: row.try_get("password_hash").map_err(|e| AppError::Internal(e.to_string()))?,
            role,
            is_active: row.try_get("is_active").map_err(|e| AppError::Internal(e.to_string()))?,
            created_at: row.try_get::<DateTime<Utc>, _>("created_at").map_err(|e| AppError::Internal(e.to_string()))?,
            updated_at: row.try_get::<DateTime<Utc>, _>("updated_at").map_err(|e| AppError::Internal(e.to_string()))?,
        })
    }
}

#[async_trait]
impl UserRepo for PgUserRepo {
    async fn count_users(&self) -> Result<i64, AppError> {
        let row = sqlx::query("SELECT COUNT(*) AS cnt FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        row.try_get("cnt")
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let row = sqlx::query(
            "SELECT id, email, full_name, password_hash, role, is_active, created_at, updated_at FROM users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        row.map(Self::row_to_user).transpose()
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError> {
        let row = sqlx::query(
            "SELECT id, email, full_name, password_hash, role, is_active, created_at, updated_at FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        row.map(Self::row_to_user).transpose()
    }

    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<User>, AppError> {
        let rows = sqlx::query(
            "SELECT id, email, full_name, password_hash, role, is_active, created_at, updated_at FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        rows.into_iter().map(Self::row_to_user).collect()
    }

    async fn create(
        &self,
        email: &str,
        full_name: &str,
        password_hash: &str,
        role: Role,
    ) -> Result<User, AppError> {
        let id = Uuid::new_v4();
        let row = sqlx::query(
            "INSERT INTO users (id, email, full_name, password_hash, role) VALUES ($1, $2, $3, $4, $5) RETURNING id, email, full_name, password_hash, role, is_active, created_at, updated_at",
        )
        .bind(id)
        .bind(email)
        .bind(full_name)
        .bind(password_hash)
        .bind(role.as_str())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("duplicate key") || msg.contains("unique") {
                AppError::Conflict("Email already registered".to_string())
            } else {
                AppError::Internal(msg)
            }
        })?;

        Self::row_to_user(row)
    }
}

pub struct PgAuditRepo {
    pool: PgPool,
}

impl PgAuditRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AuditRepo for PgAuditRepo {
    async fn record(&self, entry: &AuditEntry) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO audit_logs (id, actor_user_id, action, entity_type, entity_id, payload, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(entry.id)
        .bind(entry.actor_user_id)
        .bind(&entry.action)
        .bind(&entry.entity_type)
        .bind(&entry.entity_id)
        .bind(&entry.payload)
        .bind(entry.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<AuditEntry>, AppError> {
        let rows = sqlx::query(
            "SELECT id, actor_user_id, action, entity_type, entity_id, payload, created_at FROM audit_logs ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        rows.into_iter()
            .map(|r| {
                Ok(AuditEntry {
                    id: r.try_get("id").map_err(|e| AppError::Internal(e.to_string()))?,
                    actor_user_id: r.try_get("actor_user_id").map_err(|e| AppError::Internal(e.to_string()))?,
                    action: r.try_get("action").map_err(|e| AppError::Internal(e.to_string()))?,
                    entity_type: r.try_get("entity_type").map_err(|e| AppError::Internal(e.to_string()))?,
                    entity_id: r.try_get("entity_id").map_err(|e| AppError::Internal(e.to_string()))?,
                    payload: r.try_get("payload").map_err(|e| AppError::Internal(e.to_string()))?,
                    created_at: r.try_get("created_at").map_err(|e| AppError::Internal(e.to_string()))?,
                })
            })
            .collect()
    }
}
