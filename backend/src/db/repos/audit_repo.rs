//! Audit persistence — the only module that queries the `audits` table.

use crate::{
    db::{Param, Row},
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
