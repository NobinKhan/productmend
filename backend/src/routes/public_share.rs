//! `GET /api/v1/public/reports/{token}` — sanitized, read-only audit report.
//!
//! Supports both token types:
//! - ephemeral HMAC-signed tokens from anonymous free audits, and
//! - DB-backed `audit_shares` tokens from workspace share links (revocable).
//!
//! The projection exposes no workspace IDs, emails, or internal records.

use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    db::repos::audit_repo,
    domain::audit::AuditResponse,
    error::AppError,
    routes::{audits::response_from_stored, SharedState},
    services::ephemeral,
};

pub async fn get_public_report(
    Path(token): Path<String>,
    State(state): State<SharedState>,
) -> Result<Json<AuditResponse>, AppError> {
    // 1) Ephemeral anonymous token (stateless HMAC, 24h expiry).
    let stored = match ephemeral::verify(&state.cfg.ephemeral_token_secret, &token) {
        Ok(audit_id) => audit_repo::get_ephemeral_by_id(&state.db, &audit_id).await?,
        Err(_) => None,
    };

    // 2) DB-backed workspace share token (revocable).
    let stored = match stored {
        Some(stored) => Some(stored),
        None => match audit_repo::share_audit_id(&state.db, &token).await? {
            Some(audit_id) => audit_repo::get_by_id(&state.db, &audit_id).await?,
            None => None,
        },
    };

    let stored = stored.ok_or_else(|| {
        AppError::NotFound("This share link is invalid or has expired.".to_string())
    })?;

    Ok(Json(response_from_stored(&stored, None)?))
}
