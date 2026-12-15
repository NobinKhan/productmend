//! Audit routes. Day 1 implements the anonymous, Turnstile-protected,
//! IP-rate-limited `POST /api/v1/audits/free` SSE endpoint (Day 2 adds the
//! authenticated workspace endpoints).

use std::{convert::Infallible, net::SocketAddr, time::Duration};

use axum::{
    extract::{rejection::JsonRejection, ConnectInfo, State},
    http::HeaderMap,
    response::sse::{Event, KeepAlive, Sse},
    Json,
};
use futures_core::Stream;
use serde::Deserialize;

use crate::{
    db::repos::audit_repo::{self, NewAudit, StoredAudit},
    domain::audit::{AuditResponse, AuditStep, AuditStepEvent, ExtractedPage, SourceMode},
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

/// Anonymous free audit — streams SSE `step` progress events, then a final
/// `result` event with the full `AuditResponse` and an ephemeral share
/// token, or an `error` event if a stage fails mid-stream.
#[allow(clippy::type_complexity)]
pub async fn free_audit(
    State(state): State<SharedState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<FreeAuditRequest>, JsonRejection>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppError> {
    let Json(request) = body
        .map_err(|rejection| AppError::Validation(format!("Invalid request body: {rejection}")))?;

    // --- Pre-stream gates (must return proper HTTP status codes) ---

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

    if request.url.trim().is_empty() {
        return Err(AppError::Validation(
            "Please provide the product page URL.".to_string(),
        ));
    }
    let parsed = url::Url::parse(request.url.trim())
        .map_err(|_| AppError::Validation("Please provide a valid absolute URL.".to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::Validation(
            "Only http and https URLs are supported.".to_string(),
        ));
    }

    let pasted_html = request.html.filter(|html| html.trim().len() > 200);
    let source_mode = if pasted_html.is_some() {
        SourceMode::HtmlPaste
    } else {
        SourceMode::Url
    };

    // --- SSE pipeline ---
    let url = request.url.trim().to_string();

    let stream = async_stream::stream! {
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
                                let new_audit = NewAudit {
                                    id: ulid::Ulid::new().to_string(),
                                    workspace_id: None,
                                    created_by_user_id: None,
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
                                match persist_and_reload(&state, &new_audit).await {
                                    Ok(stored) => {
                                        let public_token = ephemeral::sign(
                                            &state.cfg.ephemeral_token_secret,
                                            &stored.id,
                                        );
                                        match response_from_stored(&stored, Some(public_token)) {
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
    };

    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    ))
}

/// Persists the audit, then reloads the stored row so `created_at` (and any
/// DB-side normalization) is authoritative.
async fn persist_and_reload(
    state: &SharedState,
    new_audit: &NewAudit,
) -> Result<StoredAudit, AppError> {
    audit_repo::insert(&state.db, new_audit).await?;
    audit_repo::get_ephemeral_by_id(&state.db, &new_audit.id)
        .await?
        .ok_or_else(|| AppError::Internal("audit row vanished after insert".to_string()))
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

/// Builds a client `AuditResponse` from a stored audit row. Used by the
/// public share view (and, on Day 2, the workspace audit endpoints).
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
