use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Dispatcher,
    Driver,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::Dispatcher => "dispatcher",
            Role::Driver => "driver",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "admin" => Some(Role::Admin),
            "dispatcher" => Some(Role::Dispatcher),
            "driver" => Some(Role::Driver),
            _ => None,
        }
    }

    pub fn can_manage_users(&self) -> bool {
        matches!(self, Role::Admin)
    }

    pub fn can_dispatch(&self) -> bool {
        matches!(self, Role::Admin | Role::Dispatcher)
    }

    pub fn can_view_analytics(&self) -> bool {
        matches!(self, Role::Admin | Role::Dispatcher)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: Role,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: Uuid,
    pub actor_user_id: Option<Uuid>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

pub fn normalize_email(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.len() < 5 || !trimmed.contains('@') || !trimmed.contains('.') {
        return Err("Invalid email format".to_string());
    }
    Ok(trimmed)
}

pub fn validate_password(raw: &str) -> Result<(), String> {
    if raw.len() < 8 {
        return Err("Password must be at least 8 characters".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_permissions_match_prd() {
        assert!(Role::Admin.can_manage_users());
        assert!(Role::Admin.can_dispatch());
        assert!(Role::Admin.can_view_analytics());

        assert!(!Role::Dispatcher.can_manage_users());
        assert!(Role::Dispatcher.can_dispatch());
        assert!(Role::Dispatcher.can_view_analytics());

        assert!(!Role::Driver.can_manage_users());
        assert!(!Role::Driver.can_dispatch());
        assert!(!Role::Driver.can_view_analytics());
    }

    #[test]
    fn email_normalization_works() {
        assert_eq!(
            normalize_email("  Admin@Fleet.ID ").unwrap(),
            "admin@fleet.id"
        );
        assert!(normalize_email("invalid").is_err());
    }

    #[test]
    fn password_validation_enforces_min_length() {
        assert!(validate_password("1234567").is_err());
        assert!(validate_password("12345678").is_ok());
    }
}
