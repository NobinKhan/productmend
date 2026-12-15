//! Cloudflare Turnstile server-side verification.
//!
//! `POST https://challenges.cloudflare.com/turnstile/v0/siteverify` with
//! `{secret, response, remoteip}` — verified live against the Cloudflare
//! docs (2026-12-15). A dev bypass flag is honored ONLY when
//! `APP_ENV=development`.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

const SITEVERIFY_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

#[derive(Serialize)]
struct SiteverifyRequest<'a> {
    secret: &'a str,
    response: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    remoteip: Option<String>,
}

#[derive(Deserialize)]
struct SiteverifyResponse {
    success: bool,
    #[serde(default, rename = "error-codes")]
    #[allow(dead_code)] // surfaced via Debug in tracing below
    error_codes: Vec<String>,
}

/// Verifies a Turnstile token. Fails closed on network errors.
pub async fn verify(
    http: &reqwest::Client,
    secret: &str,
    token: &str,
    remote_ip: Option<IpAddr>,
) -> Result<bool, AppError> {
    if token.trim().is_empty() {
        return Ok(false);
    }
    let response = http
        .post(SITEVERIFY_URL)
        .json(&SiteverifyRequest {
            secret,
            response: token,
            remoteip: remote_ip.map(|ip| ip.to_string()),
        })
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| {
            AppError::FetchFailed(format!("Turnstile verification request failed: {e}"))
        })?;

    let status = response.status();
    let body: SiteverifyResponse = response.json().await.map_err(|e| {
        AppError::FetchFailed(format!(
            "Turnstile response unreadable (HTTP {status}): {e}"
        ))
    })?;

    if !body.success {
        tracing::info!(codes = ?body.error_codes, "turnstile challenge failed");
    }
    Ok(body.success)
}
