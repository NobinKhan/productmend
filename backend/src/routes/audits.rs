//! Audit routes: anonymous free audit (Turnstile + IP rate limit), the
//! authenticated workspace audit pipeline, audit history/CRUD, and share
//! links. Both pipelines share one SSE implementation.

use std::{convert::Infallible, net::SocketAddr, time::Duration};

use axum::{
    extract::{rejection::JsonRejection, ConnectInfo, Path, Query, State},
    http::HeaderMap,
    response::sse::{Event, KeepAlive, Sse},
    Json,
};
use futures_core::Stream;
use serde::Deserialize;

use crate::{
    auth::{self, rbac::require_permission},
    db::repos::{
        audit_repo::{self, NewAudit, StoredAudit},
        workspace_repo,
    },
    domain::{
        audit::{
            AuditResponse, AuditStep, AuditStepEvent, AuditSummary, ExtractedPage, SourceMode,
        },
        tenant::{Permission, TenantContext},
    },
    error::AppError,
    routes::{client_ip, SharedState},
    services::{ephemeral, extractor, ssrf_fetch, turnstile},
};

#[derive(Debug, Deserialize)]
pub struct FreeAuditRequest {
    /// The live product page URL (also stored for pasted-HTML audits).
    pub url: String,
    /// Optional pasted HTML fallback when a store blocks scrapers.
    pub html: Option<String>,
    /// Cloudflare Turnstile token from the client widget.
    #[serde(default)]
    pub turnstile_token: String,
}

#[derive(Debug, Deserialize)]
pub struct AuditRequest {
    pub url: String,
    pub html: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PageQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Who owns the audit row being persisted.
enum AuditOwner {
    Anonymous,
    Workspace(TenantContext),
}

// ---------------------------------------------------------------------------
// Anonymous free audit
// ---------------------------------------------------------------------------

/// `POST /api/v1/audits/free` — Turnstile + IP rate-limited anonymous audit.
/// Streams SSE `step` events, then a `result` event with the full
/// `AuditResponse` and an ephemeral share token, or an `error` event.
pub async fn free_audit(
    State(state): State<SharedState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<FreeAuditRequest>, JsonRejection>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppError> {
    let Json(request) = body
        .map_err(|rejection| AppError::Validation(format!("Invalid request body: {rejection}")))?;

    let ip = client_ip(&headers, &ConnectInfo(addr));
    if !state.free_limiter.allow(ip) {
        return Err(AppError::RateLimited(format!(
            "You have used your {} free audits this hour. Try again later or sign up for a \
             workspace.",
            state.cfg.free_audits_per_hour
        )));
    }

    let bypass_turnstile = state.cfg.app_env.is_development() && state.cfg.turnstile_bypass;
    if !bypass_turnstile {
        let Some(secret) = state.cfg.turnstile_secret.as_deref() else {
            return Err(AppError::Internal(
                "Turnstile is not configured on the server.".to_string(),
            ));
        };
        let verified =
            turnstile::verify(&state.http, secret, &request.turnstile_token, Some(ip)).await?;
        if !verified {
            return Err(AppError::Validation(
                "Bot verification failed. Please refresh the page and try again.".to_string(),
            ));
        }
    }

    let (url, pasted_html, source_mode) = validate_target(&request.url, request.html)?;
    Ok(Sse::new(audit_stream(
        state,
        url,
        pasted_html,
        source_mode,
        AuditOwner::Anonymous,
    ))
    .keep_alive(KeepAlive::new().interval(Duration::from_secs(15))))
}

// ---------------------------------------------------------------------------
// Authenticated workspace audit
// ---------------------------------------------------------------------------

/// `POST /api/v1/audits` — authenticated SSE audit saved to the active
/// workspace (quota-enforced).
pub async fn create_audit(
    State(state): State<SharedState>,
    tenant: TenantContext,
    body: Result<Json<AuditRequest>, JsonRejection>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppError> {
    require_permission(tenant.role, Permission::AuditCreate)?;
    let Json(request) = body
        .map_err(|rejection| AppError::Validation(format!("Invalid request body: {rejection}")))?;

    let limit = workspace_repo::monthly_audit_limit(&state.db, &tenant.workspace_id)
        .await?
        .unwrap_or(0);
    let used = workspace_repo::count_audits_this_month(&state.db, &tenant.workspace_id).await?;
    if limit > 0 && used >= limit {
        return Err(AppError::RateLimited(format!(
            "This workspace has used its {limit} audits for the month. Upgrade the plan to run \
             more."
        )));
    }

    let (url, pasted_html, source_mode) = validate_target(&request.url, request.html)?;
    Ok(Sse::new(audit_stream(
        state,
        url,
        pasted_html,
        source_mode,
        AuditOwner::Workspace(tenant),
    ))
    .keep_alive(KeepAlive::new().interval(Duration::from_secs(15))))
}

/// `GET /api/v1/audits` — paginated workspace audit history.
pub async fn list_audits(
    State(state): State<SharedState>,
    tenant: TenantContext,
    Query(page): Query<PageQuery>,
) -> Result<Json<Vec<AuditSummary>>, AppError> {
    require_permission(tenant.role, Permission::AuditRead)?;
    let limit = page.limit.unwrap_or(20);
    let offset = page.offset.unwrap_or(0);
    Ok(Json(
        audit_repo::list_for_workspace(&state.db, &tenant, limit, offset).await?,
    ))
}

/// `GET /api/v1/audits/{id}`
pub async fn get_audit(
    State(state): State<SharedState>,
    tenant: TenantContext,
    Path(audit_id): Path<String>,
) -> Result<Json<AuditResponse>, AppError> {
    require_permission(tenant.role, Permission::AuditRead)?;
    let stored = audit_repo::get_for_workspace(&state.db, &tenant, &audit_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Audit not found.".to_string()))?;
    Ok(Json(response_from_stored(&stored, None)?))
}

/// `DELETE /api/v1/audits/{id}`
pub async fn delete_audit(
    State(state): State<SharedState>,
    tenant: TenantContext,
    Path(audit_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_permission(tenant.role, Permission::AuditDelete)?;
    let deleted = audit_repo::delete_for_workspace(&state.db, &tenant, &audit_id).await?;
    if deleted == 0 {
        return Err(AppError::NotFound("Audit not found.".to_string()));
    }
    Ok(Json(serde_json::json!({ "deleted": true })))
}

/// `POST /api/v1/audits/{id}/share` — creates (or rotates) a public link.
pub async fn share_audit(
    State(state): State<SharedState>,
    tenant: TenantContext,
    Path(audit_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_permission(tenant.role, Permission::AuditShare)?;
    if !audit_repo::workspace_owns_audit(&state.db, &tenant, &audit_id).await? {
        return Err(AppError::NotFound("Audit not found.".to_string()));
    }
    let public_token = auth::random_token()?;
    audit_repo::create_share(&state.db, &public_token, &audit_id, &tenant).await?;
    Ok(Json(serde_json::json!({
        "public_token": public_token,
    })))
}

/// `DELETE /api/v1/audits/{id}/share` — revokes active public links.
pub async fn revoke_share(
    State(state): State<SharedState>,
    tenant: TenantContext,
    Path(audit_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_permission(tenant.role, Permission::AuditShare)?;
    let revoked = audit_repo::revoke_shares(&state.db, &tenant, &audit_id).await?;
    Ok(Json(serde_json::json!({ "revoked": revoked })))
}

// ---------------------------------------------------------------------------
// Shared pipeline
// ---------------------------------------------------------------------------

fn validate_target(
    raw_url: &str,
    html: Option<String>,
) -> Result<(String, Option<String>, SourceMode), AppError> {
    if raw_url.trim().is_empty() {
        return Err(AppError::Validation(
            "Please provide the product page URL.".to_string(),
        ));
    }
    let parsed = url::Url::parse(raw_url.trim())
        .map_err(|_| AppError::Validation("Please provide a valid absolute URL.".to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::Validation(
            "Only http and https URLs are supported.".to_string(),
        ));
    }
    let pasted_html = html.filter(|html| html.trim().len() > 200);
    let source_mode = if pasted_html.is_some() {
        SourceMode::HtmlPaste
    } else {
        SourceMode::Url
    };
    Ok((raw_url.trim().to_string(), pasted_html, source_mode))
}

/// The SSE audit pipeline shared by anonymous and workspace audits.
fn audit_stream(
    state: SharedState,
    url: String,
    pasted_html: Option<String>,
    source_mode: SourceMode,
    owner: AuditOwner,
) -> impl Stream<Item = Result<Event, Infallible>> + Send + 'static {
    async_stream::stream! {
        let step = |step: AuditStep, message: &str| {
            Ok::<Event, Infallible>(
                Event::default()
                    .event("step")
                    .json_data(AuditStepEvent { step, message: message.to_string() })
                    .expect("step event always serializes"),
            )
        };

        yield step(AuditStep::FetchingPage, "Fetching the product page…");

        let fetched = match &pasted_html {
            Some(html) => Ok((url.clone(), html.clone())),
            None => ssrf_fetch::fetch_page(&state.cfg, &url)
                .await
                .map(|page| (page.final_url, page.body)),
        };

        match fetched {
            Ok((final_url, html)) => {
                yield step(AuditStep::CheckingSeoGeo, "Checking SEO & AI-search signals…");
                let page: ExtractedPage = extractor::extract(&html, &final_url);

                yield step(AuditStep::FindingConversionLeaks, "Finding conversion leaks…");
                match state.fireworks.audit_page(&page).await {
                    Ok((report, latency_ms)) => {
                        yield step(AuditStep::RewritingProductPage, "Rewriting the product page…");

                        let serialized = serde_json::to_string(&page).and_then(|extracted| {
                            serde_json::to_string(&report).map(|report_json| (extracted, report_json))
                        });
                        match serialized {
                            Ok((extracted_json, report_json)) => {
                                let (workspace_id, created_by) = match &owner {
                                    AuditOwner::Anonymous => (None, None),
                                    AuditOwner::Workspace(tenant) => (
                                        Some(tenant.workspace_id.clone()),
                                        Some(tenant.user_id.clone()),
                                    ),
                                };
                                let new_audit = NewAudit {
                                    id: ulid::Ulid::new().to_string(),
                                    workspace_id,
                                    created_by_user_id: created_by,
                                    target_url: page.url.clone(),
                                    source_mode: match source_mode {
                                        SourceMode::Url => "url",
                                        SourceMode::HtmlPaste => "html_paste",
                                    },
                                    overall_score: report.scores.overall,
                                    cro_score: report.scores.cro,
                                    seo_score: report.scores.seo,
                                    geo_score: report.scores.geo,
                                    extracted_json,
                                    report_json,
                                    model_used: state.fireworks.model.clone(),
                                    latency_ms,
                                };
                                match persist_and_reload(&state, &new_audit, &owner).await {
                                    Ok(stored) => {
                                        let public_token = match &owner {
                                            AuditOwner::Anonymous => Some(ephemeral::sign(
                                                &state.cfg.ephemeral_token_secret,
                                                &stored.id,
                                            )),
                                            AuditOwner::Workspace(_) => None,
                                        };
                                        match response_from_stored(&stored, public_token) {
                                            Ok(response) => {
                                                yield Ok(Event::default()
                                                    .event("result")
                                                    .json_data(&response)
                                                    .expect("result event always serializes"));
                                            }
                                            Err(error) => yield error_event(&error),
                                        }
                                    }
                                    Err(error) => yield error_event(&error),
                                }
                            }
                            Err(error) => {
                                yield error_event(&AppError::Internal(format!(
                                    "serializing audit data failed: {error}"
                                )));
                            }
                        }
                    }
                    Err(error) => yield error_event(&error),
                }
            }
            Err(error) => yield error_event(&error),
        }
    }
}

async fn persist_and_reload(
    state: &SharedState,
    new_audit: &NewAudit,
    owner: &AuditOwner,
) -> Result<StoredAudit, AppError> {
    audit_repo::insert(&state.db, new_audit).await?;
    let stored = match owner {
        AuditOwner::Anonymous => audit_repo::get_ephemeral_by_id(&state.db, &new_audit.id).await?,
        AuditOwner::Workspace(tenant) => {
            audit_repo::get_for_workspace(&state.db, tenant, &new_audit.id).await?
        }
    };
    stored.ok_or_else(|| AppError::Internal("audit row vanished after insert".to_string()))
}

fn error_event(error: &AppError) -> Result<Event, Infallible> {
    let message = match error {
        AppError::Internal(_) => {
            "An unexpected error occurred while auditing this page.".to_string()
        }
        other => other.to_string(),
    };
    Ok(Event::default()
        .event("error")
        .json_data(serde_json::json!({
            "code": "audit_failed",
            "message": message,
        }))
        .expect("error event always serializes"))
}

/// Builds a client `AuditResponse` from a stored audit row.
pub fn response_from_stored(
    stored: &StoredAudit,
    public_token: Option<String>,
) -> Result<AuditResponse, AppError> {
    let extracted: ExtractedPage = serde_json::from_str(&stored.extracted_json)
        .map_err(|e| AppError::Internal(format!("stored extracted facts are corrupt: {e}")))?;
    let report: crate::domain::audit::AuditReport = serde_json::from_str(&stored.report_json)
        .map_err(|e| AppError::Internal(format!("stored audit report is corrupt: {e}")))?;
    let source_mode = match stored.source_mode.as_str() {
        "html_paste" => SourceMode::HtmlPaste,
        _ => SourceMode::Url,
    };
    Ok(AuditResponse {
        id: stored.id.clone(),
        created_at: stored.created_at.clone(),
        target_url: stored.target_url.clone(),
        source_mode,
        scores: report.scores,
        summary: report.summary,
        revenue_leaks: report.revenue_leaks,
        rewritten_page: report.rewritten_page,
        seo_geo_kit: report.seo_geo_kit,
        extracted,
        model_used: stored.model_used.clone(),
        latency_ms: stored.latency_ms,
        public_token,
    })
}
