//! Unified application error type — every handler returns safe JSON errors
//! with no internal details leaked to clients.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// 400 — invalid client input (bad URL, missing fields, oversized page).
    #[error("{0}")]
    Validation(String),
    /// 401 — missing or invalid session. (Constructed by the Day-2 auth
    /// middleware.)
    #[error("Authentication required")]
    #[allow(dead_code)] // used from Day 2 (auth middleware)
    Unauthorized(String),
    /// 403 — authenticated but lacking the required RBAC permission.
    /// (Constructed by the Day-2 RBAC middleware.)
    #[error("{0}")]
    #[allow(dead_code)] // used from Day 2 (RBAC middleware)
    Forbidden(String),
    /// 404 — audit / workspace / share token not found.
    #[error("{0}")]
    NotFound(String),
    /// 413 — fetched product page exceeded the size cap.
    #[error("The product page is too large to audit (over 2 MB).")]
    PayloadTooLarge,
    /// 429 — rate limit exceeded.
    #[error("{0}")]
    RateLimited(String),
    /// 502 — target site fetch failed.
    #[error("{0}")]
    FetchFailed(String),
    /// 502 — Fireworks LLM call failed or produced schema-invalid output.
    #[error("{0}")]
    LlmFailed(String),
    /// 500 — unexpected internal error (logged with detail, returned generic).
    #[error("{0}")]
    Internal(String),
}

impl AppError {
    fn parts(&self) -> (StatusCode, &'static str, String) {
        match self {
            AppError::Validation(m) => (StatusCode::BAD_REQUEST, "validation", m.clone()),
            AppError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, "unauthorized", m.clone()),
            AppError::Forbidden(m) => (StatusCode::FORBIDDEN, "forbidden", m.clone()),
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, "not_found", m.clone()),
            AppError::PayloadTooLarge => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "payload_too_large",
                self.to_string(),
            ),
            AppError::RateLimited(m) => (StatusCode::TOO_MANY_REQUESTS, "rate_limited", m.clone()),
            AppError::FetchFailed(m) => (StatusCode::BAD_GATEWAY, "fetch_failed", m.clone()),
            AppError::LlmFailed(m) => (StatusCode::BAD_GATEWAY, "llm_failed", m.clone()),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "An unexpected internal error occurred. Please try again.".to_string(),
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = self.parts();
        if status == StatusCode::INTERNAL_SERVER_ERROR {
            tracing::error!(code, "internal error: {self}");
        }
        let body = json!({ "error": { "code": code, "message": message } });
        (status, Json(body)).into_response()
    }
}
