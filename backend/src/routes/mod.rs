//! HTTP routes and the shared application state.

pub mod audits;
pub mod auth;
pub mod health;
pub mod public_share;
pub mod workspaces;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    extract::ConnectInfo,
    http::{HeaderMap, Method},
    routing::{get, patch, post},
    Router,
};
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::{
    config::Config,
    db::Db,
    services::{fireworks::FireworksClient, rate_limit::SlidingWindowLimiter},
};

/// Shared application state, constructed once in `main`.
pub struct AppState {
    pub cfg: Config,
    pub db: Db,
    /// Shared HTTP client with SSRF-safe defaults (no redirects, timeouts).
    pub http: reqwest::Client,
    pub free_limiter: SlidingWindowLimiter,
    pub fireworks: FireworksClient,
}

pub type SharedState = Arc<AppState>;

/// Builds the full application router with CORS and security headers.
pub fn router(state: SharedState) -> Router {
    let cfg = &state.cfg;

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(
            cfg.frontend_origin
                .parse()
                .expect("FRONTEND_ORIGIN must be a valid origin URL"),
        ))
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([axum::http::header::CONTENT_TYPE])
        .allow_credentials(true);

    Router::new()
        // Health
        .route("/api/v1/health", get(health::health))
        // Auth
        .route("/api/v1/auth/register", post(auth::register))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/me", get(auth::me))
        // Workspaces & team
        .route("/api/v1/workspaces", get(workspaces::list))
        .route("/api/v1/workspaces/switch", post(workspaces::switch))
        .route(
            "/api/v1/workspaces/members",
            get(workspaces::members).post(workspaces::invite),
        )
        .route(
            "/api/v1/workspaces/members/{user_id}",
            patch(workspaces::update_role),
        )
        // Audits
        .route("/api/v1/audits/free", post(audits::free_audit))
        .route(
            "/api/v1/audits",
            get(audits::list_audits).post(audits::create_audit),
        )
        .route(
            "/api/v1/audits/{id}",
            get(audits::get_audit).delete(audits::delete_audit),
        )
        .route(
            "/api/v1/audits/{id}/share",
            post(audits::share_audit).delete(audits::revoke_share),
        )
        // Public share view
        .route(
            "/api/v1/public/reports/{token}",
            get(public_share::get_public_report),
        )
        .layer(cors)
        .with_state(state)
}

/// Resolves the client IP for rate limiting: first hop of `X-Forwarded-For`
/// (set by our reverse proxy in production), else the socket address.
pub fn client_ip(headers: &HeaderMap, addr: &ConnectInfo<SocketAddr>) -> std::net::IpAddr {
    headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .and_then(|first| first.trim().parse().ok())
        .unwrap_or_else(|| addr.0.ip())
}
