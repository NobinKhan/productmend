//! Audit persistence — the only module that queries the `audits` table.

use crate::{
    db::{Param, Row},
    domain::{
        audit::{AuditSummary, Scores, SourceMode},
        tenant::TenantContext,
    },
    error::AppError,
};

/// A newly computed audit ready for persistence.
pub struct NewAudit {
    pub id: String,
    /// `None` for ephemeral anonymous audits.
    pub workspace_id: Option<String>,
    /// `None` for anonymous audits.
    pub created_by_user_id: Option<String>,
    pub target_url: String,
    pub source_mode: &'static str,
    pub overall_score: u8,
    pub cro_score: u8,
    pub seo_score: u8,
    pub geo_score: u8,
    pub extracted_json: String,
    pub report_json: String,
    pub model_used: String,
    pub latency_ms: i64,
}

/// A stored audit row (raw strings; parsing happens in the domain layer).
/// Denormalized score columns are re-added by the Day-2 list endpoint.
pub struct StoredAudit {
    pub id: String,
    pub target_url: String,
    pub source_mode: String,
    pub extracted_json: String,
    pub report_json: String,
    pub model_used: String,
    pub latency_ms: i64,
    pub created_at: String,
}

const INSERT: &str = "INSERT INTO audits (id, workspace_id, created_by_user_id, target_url, \
    source_mode, overall_score, cro_score, seo_score, geo_score, extracted_json, report_json, \
    model_used, latency_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)";

/// Persists an audit row.
pub async fn insert(db: &crate::db::Db, audit: &NewAudit) -> Result<(), AppError> {
    db.execute(
        INSERT,
        vec![
            Param::Text(audit.id.clone()),
            opt_text(&audit.workspace_id),
            opt_text(&audit.created_by_user_id),
            Param::Text(audit.target_url.clone()),
            Param::Text(audit.source_mode.to_string()),
            Param::Int(i64::from(audit.overall_score)),
            Param::Int(i64::from(audit.cro_score)),
            Param::Int(i64::from(audit.seo_score)),
            Param::Int(i64::from(audit.geo_score)),
            Param::Text(audit.extracted_json.clone()),
            Param::Text(audit.report_json.clone()),
            Param::Text(audit.model_used.clone()),
            Param::Int(audit.latency_ms),
        ],
    )
    .await?;
    Ok(())
}

/// Loads a single ephemeral (anonymous) audit by id — used by the public
/// read-only share view for HMAC-signed ephemeral tokens.
pub async fn get_ephemeral_by_id(
    db: &crate::db::Db,
    audit_id: &str,
) -> Result<Option<StoredAudit>, AppError> {
    let rows = db
        .query(
            "SELECT id, target_url, source_mode, extracted_json, report_json, model_used, \
             latency_ms, created_at FROM audits \
             WHERE id = ?1 AND workspace_id IS NULL",
            vec![Param::Text(audit_id.to_string())],
        )
        .await?;
    Ok(rows.into_iter().next().map(parse_row))
}

fn parse_row(row: Row) -> StoredAudit {
    StoredAudit {
        id: row.text(0),
        target_url: row.text(1),
        source_mode: row.text(2),
        extracted_json: row.text(3),
        report_json: row.text(4),
        model_used: row.text(5),
        latency_ms: row.int(6),
        created_at: row.text(7),
    }
}

fn opt_text(value: &Option<String>) -> Param {
    match value {
        Some(text) => Param::Text(text.clone()),
        None => Param::Null,
    }
}

// ---------------------------------------------------------------------------
// Workspace-scoped queries (every one enforces `workspace_id = ?`)
// ---------------------------------------------------------------------------

/// Paginated audit history for the tenant's active workspace.
pub async fn list_for_workspace(
    db: &crate::db::Db,
    tenant: &TenantContext,
    limit: i64,
    offset: i64,
) -> Result<Vec<AuditSummary>, AppError> {
    let rows = db
        .query(
            "SELECT id, target_url, source_mode, overall_score, cro_score, seo_score, geo_score, \
             created_at FROM audits WHERE workspace_id = ?1 \
             ORDER BY created_at DESC LIMIT ?2 OFFSET ?3",
            vec![
                Param::Text(tenant.workspace_id.clone()),
                Param::Int(limit.clamp(1, 100)),
                Param::Int(offset.max(0)),
            ],
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| AuditSummary {
            id: row.text(0),
            target_url: row.text(1),
            source_mode: match row.text(2).as_str() {
                "html_paste" => SourceMode::HtmlPaste,
                _ => SourceMode::Url,
            },
            scores: Scores {
                overall: row.int(3).clamp(0, 100) as u8,
                cro: row.int(4).clamp(0, 100) as u8,
                seo: row.int(5).clamp(0, 100) as u8,
                geo: row.int(6).clamp(0, 100) as u8,
            },
            created_at: row.text(7),
        })
        .collect())
}

/// Full audit row scoped to the tenant's workspace.
pub async fn get_for_workspace(
    db: &crate::db::Db,
    tenant: &TenantContext,
    audit_id: &str,
) -> Result<Option<StoredAudit>, AppError> {
    let rows = db
        .query(
            "SELECT id, target_url, source_mode, extracted_json, report_json, model_used, \
             latency_ms, created_at FROM audits WHERE id = ?1 AND workspace_id = ?2",
            vec![
                Param::Text(audit_id.to_string()),
                Param::Text(tenant.workspace_id.clone()),
            ],
        )
        .await?;
    Ok(rows.into_iter().next().map(parse_row))
}

/// Deletes a workspace audit; returns rows affected (0 = not found / not
/// owned by this workspace).
pub async fn delete_for_workspace(
    db: &crate::db::Db,
    tenant: &TenantContext,
    audit_id: &str,
) -> Result<u64, AppError> {
    db.execute(
        "DELETE FROM audits WHERE id = ?1 AND workspace_id = ?2",
        vec![
            Param::Text(audit_id.to_string()),
            Param::Text(tenant.workspace_id.clone()),
        ],
    )
    .await
}

/// True when the audit exists inside the tenant's workspace.
pub async fn workspace_owns_audit(
    db: &crate::db::Db,
    tenant: &TenantContext,
    audit_id: &str,
) -> Result<bool, AppError> {
    let rows = db
        .query(
            "SELECT 1 FROM audits WHERE id = ?1 AND workspace_id = ?2",
            vec![
                Param::Text(audit_id.to_string()),
                Param::Text(tenant.workspace_id.clone()),
            ],
        )
        .await?;
    Ok(!rows.is_empty())
}

// ---------------------------------------------------------------------------
// Public share links (`audit_shares`)
// ---------------------------------------------------------------------------

pub async fn create_share(
    db: &crate::db::Db,
    public_token: &str,
    audit_id: &str,
    tenant: &TenantContext,
) -> Result<(), AppError> {
    // One active share per audit: revoke any previous links first.
    db.execute(
        "UPDATE audit_shares SET revoked_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') \
         WHERE audit_id = ?1 AND workspace_id = ?2 AND revoked_at IS NULL",
        vec![
            Param::Text(audit_id.to_string()),
            Param::Text(tenant.workspace_id.clone()),
        ],
    )
    .await?;
    db.execute(
        "INSERT INTO audit_shares (public_token, audit_id, workspace_id, created_by_user_id) \
         VALUES (?1, ?2, ?3, ?4)",
        vec![
            Param::Text(public_token.to_string()),
            Param::Text(audit_id.to_string()),
            Param::Text(tenant.workspace_id.clone()),
            Param::Text(tenant.user_id.clone()),
        ],
    )
    .await?;
    Ok(())
}

/// Revokes every active share link for an audit in this workspace.
pub async fn revoke_shares(
    db: &crate::db::Db,
    tenant: &TenantContext,
    audit_id: &str,
) -> Result<u64, AppError> {
    db.execute(
        "UPDATE audit_shares SET revoked_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') \
         WHERE audit_id = ?1 AND workspace_id = ?2 AND revoked_at IS NULL",
        vec![
            Param::Text(audit_id.to_string()),
            Param::Text(tenant.workspace_id.clone()),
        ],
    )
    .await
}

/// Looks up an active share token, returning the audit id it points at.
pub async fn share_audit_id(
    db: &crate::db::Db,
    public_token: &str,
) -> Result<Option<String>, AppError> {
    let rows = db
        .query(
            "SELECT audit_id FROM audit_shares \
             WHERE public_token = ?1 AND revoked_at IS NULL",
            vec![Param::Text(public_token.to_string())],
        )
        .await?;
    Ok(rows.into_iter().next().map(|row| row.text(0)))
}

/// Loads any audit by id (used by the public share view after the token has
/// been validated).
pub async fn get_by_id(
    db: &crate::db::Db,
    audit_id: &str,
) -> Result<Option<StoredAudit>, AppError> {
    let rows = db
        .query(
            "SELECT id, target_url, source_mode, extracted_json, report_json, model_used, \
             latency_ms, created_at FROM audits WHERE id = ?1",
            vec![Param::Text(audit_id.to_string())],
        )
        .await?;
    Ok(rows.into_iter().next().map(parse_row))
}
