//! Extra HTTP handlers: record edit/delete, CSV export, receipt uploads and the live SSE stream.

use std::{convert::Infallible, path::PathBuf};

use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    Json,
};
use chrono::NaiveDate;
use futures::{Stream, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{extract_claims, require_staff, AppState};
use crate::domain::fleet::{DriverStatus, SimType, VehicleStatus, VehicleType};
use crate::error::AppError;
use crate::ports::{UpdateDriverInput, UpdateVehicleInput};

// ─── Vehicles ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct UpdateVehicleReq {
    plate_number: String,
    brand: String,
    model: String,
    year: i32,
    vehicle_type: VehicleType,
    odometer_km: i64,
    status: VehicleStatus,
    stnk_annual_expiry: Option<NaiveDate>,
    stnk_5year_expiry: Option<NaiveDate>,
    kir_expiry: Option<NaiveDate>,
    insurance_expiry: Option<NaiveDate>,
}

pub async fn get_vehicle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    require_staff(&claims)?;
    let v = state.fleet.get_vehicle(id).await?;
    Ok(Json(json!({ "vehicle": v })))
}

pub async fn update_vehicle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateVehicleReq>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let v = state
        .fleet
        .update_vehicle(
            &claims,
            id,
            UpdateVehicleInput {
                plate_number: req.plate_number,
                brand: req.brand,
                model: req.model,
                year: req.year,
                vehicle_type: req.vehicle_type,
                odometer_km: req.odometer_km,
                status: req.status,
                stnk_annual_expiry: req.stnk_annual_expiry,
                stnk_5year_expiry: req.stnk_5year_expiry,
                kir_expiry: req.kir_expiry,
                insurance_expiry: req.insurance_expiry,
            },
        )
        .await?;
    Ok(Json(json!({ "vehicle": v })))
}

pub async fn delete_vehicle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let claims = extract_claims(&state, &headers)?;
    state.fleet.delete_vehicle(&claims, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ─── Drivers ──────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct UpdateDriverReq {
    user_id: Option<Uuid>,
    full_name: String,
    phone_wa: String,
    sim_type: SimType,
    sim_expiry: NaiveDate,
    assigned_vehicle_id: Option<Uuid>,
    status: DriverStatus,
}

pub async fn update_driver(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateDriverReq>,
) -> Result<Json<Value>, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let d = state
        .fleet
        .update_driver(
            &claims,
            id,
            UpdateDriverInput {
                user_id: req.user_id,
                full_name: req.full_name,
                phone_wa: req.phone_wa,
                sim_type: req.sim_type,
                sim_expiry: req.sim_expiry,
                assigned_vehicle_id: req.assigned_vehicle_id,
                status: req.status,
            },
        )
        .await?;
    Ok(Json(json!({ "driver": d })))
}

pub async fn delete_driver(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let claims = extract_claims(&state, &headers)?;
    state.fleet.delete_driver(&claims, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ─── CSV export ───────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct ExportQuery {
    kind: Option<String>,
}

pub async fn export_csv(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<ExportQuery>,
) -> Result<Response, AppError> {
    let claims = extract_claims(&state, &headers)?;
    let kind = q.kind.unwrap_or_else(|| "trips".to_string());
    let csv = state.fleet.export_csv(&claims, &kind).await?;
    let filename = format!("fleetos-{kind}-{}.csv", chrono::Utc::now().format("%Y%m%d"));
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        // BOM so Excel opens UTF-8 correctly.
        format!("\u{feff}{csv}"),
    )
        .into_response())
}

// ─── Receipt / document uploads ───────────────────────────────────────────────

/// Detects the real file type from magic bytes (never trusts the client's MIME type).
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("png")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.starts_with(b"%PDF") {
        Some("pdf")
    } else {
        None
    }
}

/// Only `<uuid>.<known-ext>` names are served (blocks path traversal).
pub fn safe_upload_name(name: &str) -> Option<&'static str> {
    let (stem, ext) = name.rsplit_once('.')?;
    Uuid::parse_str(stem).ok()?;
    match ext {
        "jpg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        "pdf" => Some("application/pdf"),
        _ => None,
    }
}

pub async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let _claims = extract_claims(&state, &headers)?;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Invalid upload: {e}")))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let bytes = field
            .bytes()
            .await
            .map_err(|e| AppError::Validation(format!("Invalid upload: {e}")))?;
        if bytes.is_empty() {
            return Err(AppError::Validation("File is empty".to_string()));
        }
        if bytes.len() > state.max_upload_bytes {
            return Err(AppError::Validation("File is too large".to_string()));
        }
        let ext = sniff(&bytes).ok_or_else(|| {
            AppError::Validation("Only JPEG, PNG, WebP or PDF files are allowed".to_string())
        })?;
        let name = format!("{}.{ext}", Uuid::new_v4());
        tokio::fs::create_dir_all(&state.upload_dir)
            .await
            .map_err(|e| AppError::Internal(format!("upload dir: {e}")))?;
        tokio::fs::write(PathBuf::from(&state.upload_dir).join(&name), &bytes)
            .await
            .map_err(|e| AppError::Internal(format!("upload write: {e}")))?;
        return Ok((
            StatusCode::CREATED,
            Json(json!({ "url": format!("/api/uploads/{name}"), "bytes": bytes.len(), "type": ext })),
        ));
    }
    Err(AppError::Validation("Missing 'file' field".to_string()))
}

pub async fn serve_upload(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Response, AppError> {
    let mime = safe_upload_name(&name)
        .ok_or_else(|| AppError::NotFound("File not found".to_string()))?;
    let bytes = tokio::fs::read(PathBuf::from(&state.upload_dir).join(&name))
        .await
        .map_err(|_| AppError::NotFound("File not found".to_string()))?;
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "private, max-age=86400"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        bytes,
    )
        .into_response())
}

// ─── Live stream (SSE, fed by NATS) ───────────────────────────────────────────

#[derive(Deserialize)]
pub struct StreamQuery {
    token: String,
}

pub async fn live_stream(
    State(state): State<AppState>,
    Query(q): Query<StreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppError> {
    // EventSource cannot send headers, so the token comes as a query param.
    let claims = state.auth.verify_token(&q.token)?;
    require_staff(&claims)?;
    let sub = state
        .nats
        .subscribe("fleet.>")
        .await
        .map_err(|e| AppError::Internal(format!("nats subscribe failed: {e}")))?;
    let stream = sub.map(|msg| {
        let payload: Value = serde_json::from_slice(&msg.payload).unwrap_or(Value::Null);
        Ok(Event::default().data(
            json!({ "subject": msg.subject.to_string(), "payload": payload }).to_string(),
        ))
    });
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniff_detects_known_types() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(sniff(&[0x89, b'P', b'N', b'G', 0x0D]), Some("png"));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(sniff(b"%PDF-1.7"), Some("pdf"));
    }

    #[test]
    fn sniff_rejects_unknown_and_spoofed() {
        assert_eq!(sniff(b"<html>"), None);
        assert_eq!(sniff(b"MZ\x90\x00"), None);
        assert_eq!(sniff(b""), None);
        assert_eq!(sniff(b"RIFF\0\0\0\0WAVE"), None);
    }

    #[test]
    fn upload_names_block_traversal() {
        assert_eq!(
            safe_upload_name("6f1b9c1e-1111-4a4a-9b9b-123456789abc.jpg"),
            Some("image/jpeg")
        );
        assert_eq!(safe_upload_name("../../etc/passwd"), None);
        assert_eq!(safe_upload_name("6f1b9c1e-1111-4a4a-9b9b-123456789abc.exe"), None);
        assert_eq!(safe_upload_name("not-a-uuid.png"), None);
        assert_eq!(safe_upload_name("noext"), None);
    }
}
