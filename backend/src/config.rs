//! Typed environment configuration for ProductMend.
//!
//! Never `unwrap()`s: every parse failure surfaces as a human-readable
//! error string that `main` prints before exiting.

use std::env;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnv {
    Development,
    Production,
}

impl AppEnv {
    fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "development" | "dev" => Ok(Self::Development),
            "production" | "prod" => Ok(Self::Production),
            other => Err(format!(
                "Invalid APP_ENV '{other}'. Expected 'development' or 'production'."
            )),
        }
    }

    pub fn is_development(self) -> bool {
        self == Self::Development
    }
}

/// Full runtime configuration, loaded once at startup.
#[derive(Debug, Clone)]
pub struct Config {
    pub app_env: AppEnv,
    pub port: u16,
    /// Local Turso database file path.
    pub database_path: String,
    /// Optional Turso cloud sync remote (`turso::sync::Builder`).
    pub turso_remote_url: Option<String>,
    pub turso_auth_token: Option<String>,
    /// Allowed CORS origin for the frontend (strict allowlist).
    pub frontend_origin: String,
    pub fireworks_api_key: Option<String>,
    pub fireworks_base_url: String,
    /// Default: fast open-weight serverless snapshot (verified live on fireworks.ai/models).
    pub fireworks_model: String,
    pub turnstile_secret: Option<String>,
    /// Turnstile bypass flag — honored ONLY when `APP_ENV=development`.
    pub turnstile_bypass: bool,
    /// HMAC secret for signing ephemeral anonymous share tokens.
    pub ephemeral_token_secret: String,
    /// Anonymous free-audit rate limit (per IP per hour).
    pub free_audits_per_hour: u32,
    /// SSRF fetcher limits (see ARCHITECTURE.md §4).
    pub fetch_connect_timeout_secs: u64,
    pub fetch_total_timeout_secs: u64,
    pub fetch_max_redirects: u32,
    pub fetch_max_body_bytes: usize,
}

fn env_string(key: &str, default: &str) -> String {
    let value = env::var(key).unwrap_or_default();
    if value.trim().is_empty() {
        default.to_string()
    } else {
        value.trim().to_string()
    }
}

fn env_optional(key: &str) -> Option<String> {
    let value = env::var(key).unwrap_or_default();
    let value = value.trim().to_string();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn env_bool(key: &str, default: bool) -> bool {
    let value = env::var(key).unwrap_or_default();
    match value.trim().to_ascii_lowercase().as_str() {
        "" => default,
        "1" | "true" | "yes" | "on" => true,
        "0" | "false" | "no" | "off" => false,
        _ => default,
    }
}

fn env_u32(key: &str, default: u32) -> Result<u32, String> {
    let value = env::var(key).unwrap_or_default();
    if value.trim().is_empty() {
        return Ok(default);
    }
    value
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("Invalid {key}: expected a positive integer, got '{value}'."))
}

impl Config {
    /// Loads configuration from environment variables, validating required
    /// production secrets. Returns `Err` with a clear message on bad input.
    pub fn from_env() -> Result<Self, String> {
        let app_env = AppEnv::parse(&env_string("APP_ENV", "development"))?;

        let cfg = Self {
            app_env,
            port: env_u32("PORT", 8080)? as u16,
            database_path: env_string("DATABASE_PATH", "productmend.db"),
            turso_remote_url: env_optional("TURSO_REMOTE_URL"),
            turso_auth_token: env_optional("TURSO_AUTH_TOKEN"),
            frontend_origin: env_string("FRONTEND_ORIGIN", "http://localhost:5173"),
            fireworks_api_key: env_optional("FIREWORKS_API_KEY"),
            fireworks_base_url: env_string(
                "FIREWORKS_BASE_URL",
                "https://api.fireworks.ai/inference/v1",
            ),
            fireworks_model: env_string(
                "FIREWORKS_MODEL",
                "accounts/fireworks/models/deepseek-ai/deepseek-v4p1-flash-1214",
            ),
            // In development we default to the documented Turnstile always-pass
            // test secret key so the free flow works without dashboard setup.
            turnstile_secret: env_optional("TURNSTILE_SECRET").or(if app_env.is_development() {
                Some("1x0000000000000000000000000000000AA".to_string())
            } else {
                None
            }),
            turnstile_bypass: env_bool("TURNSTILE_BYPASS", app_env.is_development()),
            ephemeral_token_secret: env_string(
                "EPHEMERAL_TOKEN_SECRET",
                "dev-only-ephemeral-secret-change-me",
            ),
            free_audits_per_hour: env_u32("FREE_AUDITS_PER_HOUR", 2)?,
            fetch_connect_timeout_secs: env_u64("FETCH_CONNECT_TIMEOUT_SECS", 8)?,
            fetch_total_timeout_secs: env_u64("FETCH_TOTAL_TIMEOUT_SECS", 16)?,
            fetch_max_redirects: env_u32("FETCH_MAX_REDIRECTS", 3)?,
            fetch_max_body_bytes: env_usize("FETCH_MAX_BODY_BYTES", 4 * 1024 * 1024)?,
        };

        if app_env == AppEnv::Production {
            if cfg.fireworks_api_key.is_none() {
                return Err("FIREWORKS_API_KEY is required in production.".to_string());
            }
            if cfg.turnstile_secret.is_none() {
                return Err("TURNSTILE_SECRET is required in production.".to_string());
            }
            if cfg.ephemeral_token_secret == "dev-only-ephemeral-secret-change-me" {
                return Err(
                    "EPHEMERAL_TOKEN_SECRET must be set to a strong random value in production."
                        .to_string(),
                );
            }
        }
        Ok(cfg)
    }
}

fn env_usize(key: &str, default: usize) -> Result<usize, String> {
    let value = env::var(key).unwrap_or_default();
    if value.trim().is_empty() {
        return Ok(default);
    }
    value
        .trim()
        .parse::<usize>()
        .map_err(|_| format!("Invalid {key}: expected a positive integer, got '{value}'."))
}

fn env_u64(key: &str, default: u64) -> Result<u64, String> {
    let value = env::var(key).unwrap_or_default();
    if value.trim().is_empty() {
        return Ok(default);
    }
    value
        .trim()
        .parse::<u64>()
        .map_err(|_| format!("Invalid {key}: expected a positive integer, got '{value}'."))
}
