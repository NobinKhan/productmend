//! `GET /api/v1/public/reports/{token}` — sanitized, read-only audit report.
//!
//! Day 1 supports ephemeral HMAC-signed tokens from anonymous free audits
//! (workspace_id IS NULL). Day 2 adds the DB-backed `audit_shares` lookup
//! for workspace-generated links. The projection exposes no workspace IDs,
//! emails, or internal records — only the `AuditResponse` payload.

use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    db::repos::audit_repo,
    error::AppError,
    routes::{audits::response_from_stored, SharedState},
    services::ephemeral,
};

pub async fn get_public_report(
    Path(token): Path<String>,
    State(state): State<SharedState>,
) -> Result<Json<crate::domain::audit::AuditResponse>, AppError> {
    let audit_id = ephemeral::verify(&state.cfg.ephemeral_token_secret, &token)?;

    let stored = audit_repo::get_ephemeral_by_id(&state.db, &audit_id)
        .await?
        .ok_or_else(|| {
            AppError::NotFound("This share link is invalid or has expired.".to_string())
        })?;

    let response = response_from_stored(&stored, None)?;
    Ok(Json(response))
}
