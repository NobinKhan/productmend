//! ProductMend backend — Rust (Axum 0.8) + Turso-Rust (`turso` crate).
//!
//! Entry point: loads typed env config, opens/migrates the database, wires
//! the SSRF-safe HTTP client, Turnstile, rate limiter, and Fireworks client
//! into shared state, and serves the API with CORS + security headers.

mod auth;
mod config;
mod db;
mod domain;
mod error;
mod routes;
mod services;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::serve;
use tower_http::set_header::SetResponseHeaderLayer;
use tracing_subscriber::EnvFilter;

use crate::{
    config::Config,
    db::Db,
    routes::{router, AppState},
    services::{fireworks::FireworksClient, rate_limit::SlidingWindowLimiter},
};

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to build tokio runtime");
    runtime.block_on(async_main());
}

async fn async_main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let cfg = match Config::from_env() {
        Ok(cfg) => cfg,
        Err(error) => {
            eprintln!("Configuration error: {error}");
            std::process::exit(1);
        }
    };
    let port = cfg.port;
    tracing::info!(
        env = if cfg.app_env.is_development() { "development" } else { "production" },
        model = %cfg.fireworks_model,
        "starting ProductMend backend"
    );

    let db = match Db::connect_and_migrate(&cfg).await {
        Ok(db) => db,
        Err(error) => {
            eprintln!("Database error: {error}");
            std::process::exit(1);
        }
    };

    // Shared HTTP client with SSRF-safe defaults: no automatic redirects
    // (each hop is re-validated manually in ssrf_fetch), connect + total
    // timeouts.
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(cfg.fetch_connect_timeout_secs))
        .timeout(Duration::from_secs(cfg.fetch_total_timeout_secs))
        .build()
        .expect("failed to build HTTP client");

    let fireworks = FireworksClient::new(
        http.clone(),
        cfg.fireworks_base_url.clone(),
        cfg.fireworks_api_key.clone().unwrap_or_default(),
        cfg.fireworks_model.clone(),
    );

    let state = Arc::new(AppState {
        free_limiter: SlidingWindowLimiter::new(
            Duration::from_secs(3600),
            cfg.free_audits_per_hour,
        ),
        cfg,
        db,
        http,
        fireworks,
    });

    let app = router(state)
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::X_CONTENT_TYPE_OPTIONS,
            axum::http::HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::X_FRAME_OPTIONS,
            axum::http::HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::CONTENT_SECURITY_POLICY,
            axum::http::HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'"),
        ));

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|error| {
            eprintln!("Failed to bind {addr}: {error}");
            std::process::exit(1);
        });

    tracing::info!(%addr, "listening");

    if let Err(error) = serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    {
        eprintln!("Server error: {error}");
        std::process::exit(1);
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
