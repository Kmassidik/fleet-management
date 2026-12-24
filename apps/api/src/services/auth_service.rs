use std::sync::Arc;

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::domain::auth::{normalize_email, validate_password, AuditEntry, Role, User};
use crate::error::AppError;
use crate::ports::{AuditRepo, UserRepo};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: Role,
    pub exp: usize,
    pub iat: usize,
}

pub struct AuthService {
    users: Arc<dyn UserRepo>,
    audits: Arc<dyn AuditRepo>,
    jwt_secret: String,
    bootstrap_token: String,
}

impl AuthService {
    pub fn new(
        users: Arc<dyn UserRepo>,
        audits: Arc<dyn AuditRepo>,
        jwt_secret: String,
        bootstrap_token: String,
    ) -> Self {
        Self {
            users,
            audits,
            jwt_secret,
            bootstrap_token,
        }
    }

    pub fn hash_password(password: &str) -> Result<String, AppError> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AppError::Internal(format!("password hash failed: {e}")))
    }

    pub fn verify_password(password: &str, hash: &str) -> bool {
        let Ok(parsed) = PasswordHash::new(hash) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    }

    pub fn issue_token(&self, user: &User) -> Result<String, AppError> {
        let now = Utc::now();
        let exp = (now + Duration::hours(24)).timestamp() as usize;
        let claims = Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            role: user.role,
            exp,
            iat: now.timestamp() as usize,
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(format!("jwt encode failed: {e}")))
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, AppError> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|_| AppError::Unauthorized("Invalid or expired token".to_string()))
    }

    pub async fn bootstrap_admin(
        &self,
        provided_token: &str,
        email: &str,
        full_name: &str,
        password: &str,
    ) -> Result<(User, String), AppError> {
        if self.bootstrap_token.len() < 8 {
            return Err(AppError::Forbidden(
                "ADMIN_BOOTSTRAP_TOKEN is not configured".to_string(),
            ));
        }
        let valid: bool = self
            .bootstrap_token
            .as_bytes()
            .ct_eq(provided_token.as_bytes())
            .into();
        if !valid {
            return Err(AppError::Unauthorized("Invalid bootstrap token".to_string()));
        }
        if self.users.count_users().await? > 0 {
            return Err(AppError::Conflict(
                "Bootstrap already completed; users exist".to_string(),
            ));
        }

        let norm_email = normalize_email(email).map_err(AppError::Validation)?;
        validate_password(password).map_err(AppError::Validation)?;
        let hash = Self::hash_password(password)?;
        let user = self
            .users
            .create(&norm_email, full_name.trim(), &hash, Role::Admin)
            .await?;

        self.audits
            .record(&AuditEntry {
                id: Uuid::new_v4(),
                actor_user_id: Some(user.id),
                action: "admin.bootstrap".to_string(),
                entity_type: "user".to_string(),
                entity_id: user.id.to_string(),
                payload: json!({ "email": user.email, "role": "admin" }),
                created_at: Utc::now(),
            })
            .await?;

        let token = self.issue_token(&user)?;
        Ok((user, token))
    }

    pub async fn login(&self, email: &str, password: &str) -> Result<(User, String), AppError> {
        let norm_email = normalize_email(email).map_err(AppError::Validation)?;
        let user = self
            .users
            .find_by_email(&norm_email)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;

        if !user.is_active || !Self::verify_password(password, &user.password_hash) {
            return Err(AppError::Unauthorized(
                "Invalid email or password".to_string(),
            ));
        }

        let token = self.issue_token(&user)?;
        Ok((user, token))
    }

    pub async fn create_user(
        &self,
        actor: &Claims,
        email: &str,
        full_name: &str,
        password: &str,
        role: Role,
    ) -> Result<User, AppError> {
        if !actor.role.can_manage_users() {
            return Err(AppError::Forbidden("Admin role required".to_string()));
        }
        let norm_email = normalize_email(email).map_err(AppError::Validation)?;
        validate_password(password).map_err(AppError::Validation)?;
        if full_name.trim().is_empty() {
            return Err(AppError::Validation("full_name is required".to_string()));
        }

        let hash = Self::hash_password(password)?;
        let created = self
            .users
            .create(&norm_email, full_name.trim(), &hash, role)
            .await?;

        self.audits
            .record(&AuditEntry {
                id: Uuid::new_v4(),
                actor_user_id: Uuid::parse_str(&actor.sub).ok(),
                action: "user.create".to_string(),
                entity_type: "user".to_string(),
                entity_id: created.id.to_string(),
                payload: json!({ "email": created.email, "role": created.role.as_str() }),
                created_at: Utc::now(),
            })
            .await?;

        Ok(created)
    }

    pub async fn list_users(
        &self,
        actor: &Claims,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<User>, AppError> {
        if !actor.role.can_manage_users() {
            return Err(AppError::Forbidden("Admin role required".to_string()));
        }
        self.users.list(limit.clamp(1, 100), offset.max(0)).await
    }

    pub async fn list_audits(
        &self,
        actor: &Claims,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<AuditEntry>, AppError> {
        if !actor.role.can_manage_users() {
            return Err(AppError::Forbidden("Admin role required".to_string()));
        }
        self.audits.list(limit.clamp(1, 100), offset.max(0)).await
    }

    pub async fn get_me(&self, claims: &Claims) -> Result<User, AppError> {
        let id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthorized("Invalid subject".to_string()))?;
        self.users
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))
    }
}
