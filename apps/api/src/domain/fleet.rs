use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ─── Module 1: Vehicles & Drivers ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VehicleType {
    BlindVan,
    EngkelCde,
    Cdd,
    Pickup,
    Mpv,
}

impl VehicleType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BlindVan => "blind_van",
            Self::EngkelCde => "engkel_cde",
            Self::Cdd => "cdd",
            Self::Pickup => "pickup",
            Self::Mpv => "mpv",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "blind_van" => Some(Self::BlindVan),
            "engkel_cde" => Some(Self::EngkelCde),
            "cdd" => Some(Self::Cdd),
            "pickup" => Some(Self::Pickup),
            "mpv" => Some(Self::Mpv),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VehicleStatus {
    Available,
    OnTrip,
    Maintenance,
    Inactive,
}

impl VehicleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::OnTrip => "on_trip",
            Self::Maintenance => "maintenance",
            Self::Inactive => "inactive",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "available" => Some(Self::Available),
            "on_trip" => Some(Self::OnTrip),
            "maintenance" => Some(Self::Maintenance),
            "inactive" => Some(Self::Inactive),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vehicle {
    pub id: Uuid,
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimType {
    SimA,
    SimB1,
    SimB2,
}

impl SimType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SimA => "sim_a",
            Self::SimB1 => "sim_b1",
            Self::SimB2 => "sim_b2",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "sim_a" => Some(Self::SimA),
            "sim_b1" => Some(Self::SimB1),
            "sim_b2" => Some(Self::SimB2),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriverStatus {
    Available,
    OnDuty,
    Off,
}

impl DriverStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::OnDuty => "on_duty",
            Self::Off => "off",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "available" => Some(Self::Available),
            "on_duty" => Some(Self::OnDuty),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Driver {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub full_name: String,
    pub phone_wa: String,
    pub sim_type: SimType,
    pub sim_expiry: NaiveDate,
    pub assigned_vehicle_id: Option<Uuid>,
    pub status: DriverStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub fn normalize_plate(raw: &str) -> Result<String, String> {
    let cleaned: String = raw
        .trim()
        .to_ascii_uppercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.len() < 4 || cleaned.len() > 16 {
        return Err("Nomor polisi harus 4–16 karakter".to_string());
    }
    Ok(cleaned)
}

// ─── Module 2: Trips & Dispatch FSM ───────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TripStatus {
    Scheduled,
    InProgress,
    Completed,
    Cancelled,
}

impl TripStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Scheduled => "scheduled",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "scheduled" => Some(Self::Scheduled),
            "in_progress" => Some(Self::InProgress),
            "completed" => Some(Self::Completed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Strict finite-state machine (also formally verified in Bend)
    pub fn can_transition_to(&self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Scheduled, Self::InProgress)
                | (Self::Scheduled, Self::Cancelled)
                | (Self::InProgress, Self::Completed)
                | (Self::InProgress, Self::Cancelled)
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trip {
    pub id: Uuid,
    pub vehicle_id: Uuid,
    pub driver_id: Uuid,
    pub origin: String,
    pub destination: String,
    pub cargo_notes: String,
    pub scheduled_departure: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub start_odometer_km: Option<i64>,
    pub end_odometer_km: Option<i64>,
    pub distance_km: Option<i64>,
    pub status: TripStatus,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub fn compute_trip_distance(start_km: i64, end_km: i64) -> Result<i64, String> {
    if start_km < 0 || end_km < start_km {
        return Err("Odometer akhir harus >= odometer awal".to_string());
    }
    Ok(end_km - start_km)
}

// ─── Module 3: Maintenance & Compliance Reminders ─────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceType {
    OilChange,
    Tires,
    Brakes,
    Repair,
    TaxKir,
    Other,
}

impl ServiceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OilChange => "oil_change",
            Self::Tires => "tires",
            Self::Brakes => "brakes",
            Self::Repair => "repair",
            Self::TaxKir => "tax_kir",
            Self::Other => "other",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "oil_change" => Some(Self::OilChange),
            "tires" => Some(Self::Tires),
            "brakes" => Some(Self::Brakes),
            "repair" => Some(Self::Repair),
            "tax_kir" => Some(Self::TaxKir),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceLog {
    pub id: Uuid,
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
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComplianceLevel {
    Expired,
    DueSoon,
    Valid,
}

/// Deterministic expiry classifier (formally verified in Bend):
/// days_left < 0 => Expired (red)
/// 0..=30 => DueSoon (amber)
/// > 30 => Valid (green)
pub fn classify_expiry(today: NaiveDate, expiry: NaiveDate) -> (ComplianceLevel, i64) {
    let days = (expiry - today).num_days();
    let level = if days < 0 {
        ComplianceLevel::Expired
    } else if days <= 30 {
        ComplianceLevel::DueSoon
    } else {
        ComplianceLevel::Valid
    };
    (level, days)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceAlert {
    pub entity_type: String,
    pub entity_id: Uuid,
    pub label: String,
    pub document: String,
    pub expiry_date: NaiveDate,
    pub days_remaining: i64,
    pub level: ComplianceLevel,
}

// ─── Module 4: Fuel Logs & Cost Analytics (Rp) ────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FuelType {
    SolarBiosolar,
    Dexlite,
    Pertalite,
    Pertamax,
}

impl FuelType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SolarBiosolar => "solar_biosolar",
            Self::Dexlite => "dexlite",
            Self::Pertalite => "pertalite",
            Self::Pertamax => "pertamax",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "solar_biosolar" => Some(Self::SolarBiosolar),
            "dexlite" => Some(Self::Dexlite),
            "pertalite" => Some(Self::Pertalite),
            "pertamax" => Some(Self::Pertamax),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FuelLog {
    pub id: Uuid,
    pub vehicle_id: Uuid,
    pub driver_id: Option<Uuid>,
    pub trip_id: Option<Uuid>,
    pub logged_at: DateTime<Utc>,
    pub fuel_type: FuelType,
    pub liters: f64,
    pub total_cost_rp: i64,
    pub odometer_km: i64,
    pub receipt_url: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// Safe km/L and Rp/km efficiency calculation (zero-safe, formally verified in Bend)
pub fn compute_efficiency(distance_km: i64, total_liters: f64, total_cost_rp: i64) -> (f64, f64) {
    let km_per_liter = if distance_km > 0 && total_liters > 0.0 {
        (distance_km as f64 / total_liters * 100.0).round() / 100.0
    } else {
        0.0
    };
    let rp_per_km = if distance_km > 0 && total_cost_rp >= 0 {
        (total_cost_rp as f64 / distance_km as f64 * 100.0).round() / 100.0
    } else {
        0.0
    };
    (km_per_liter, rp_per_km)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plate_normalization() {
        assert_eq!(normalize_plate(" b  1234  xyz ").unwrap(), "B 1234 XYZ");
        assert!(normalize_plate("AB").is_err());
    }

    #[test]
    fn trip_fsm_transitions() {
        assert!(TripStatus::Scheduled.can_transition_to(TripStatus::InProgress));
        assert!(TripStatus::Scheduled.can_transition_to(TripStatus::Cancelled));
        assert!(TripStatus::InProgress.can_transition_to(TripStatus::Completed));
        assert!(TripStatus::InProgress.can_transition_to(TripStatus::Cancelled));

        assert!(!TripStatus::Scheduled.can_transition_to(TripStatus::Completed));
        assert!(!TripStatus::Completed.can_transition_to(TripStatus::InProgress));
        assert!(!TripStatus::Cancelled.can_transition_to(TripStatus::InProgress));
    }

    #[test]
    fn odometer_distance_math() {
        assert_eq!(compute_trip_distance(1000, 1250).unwrap(), 250);
        assert_eq!(compute_trip_distance(1000, 1000).unwrap(), 0);
        assert!(compute_trip_distance(1250, 1000).is_err());
    }

    #[test]
    fn compliance_expiry_boundaries() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        assert_eq!(
            classify_expiry(today, NaiveDate::from_ymd_opt(2026, 12, 23).unwrap()),
            (ComplianceLevel::Expired, -1)
        );
        assert_eq!(
            classify_expiry(today, today),
            (ComplianceLevel::DueSoon, 0)
        );
        assert_eq!(
            classify_expiry(today, NaiveDate::from_ymd_opt(2027, 1, 23).unwrap()),
            (ComplianceLevel::DueSoon, 30)
        );
        assert_eq!(
            classify_expiry(today, NaiveDate::from_ymd_opt(2027, 1, 24).unwrap()),
            (ComplianceLevel::Valid, 31)
        );
    }

    #[test]
    fn efficiency_zero_safe() {
        assert_eq!(compute_efficiency(0, 50.0, 500_000), (0.0, 0.0));
        assert_eq!(compute_efficiency(200, 0.0, 500_000), (0.0, 2500.0));
        assert_eq!(compute_efficiency(200, 20.0, 200_000), (10.0, 1000.0));
    }
}
