//! Centralized authentication: Argon2id passwords, opaque HTTP-only session
//! cookies (only the SHA-256 hash is stored), and the RBAC matrix.
//! Everything auth-related lives in this module — handlers never implement
//! their own role checks.

pub mod middleware;
pub mod rbac;

use argon2::{
    password_hash::{PasswordHasher, PasswordVerifier},
    Argon2,
};
use sha2::{Digest, Sha256};

use crate::error::AppError;

/// Session cookie name.
pub const SESSION_COOKIE: &str = "pm_session";
/// Session lifetime in days.
pub const SESSION_DAYS: i64 = 7;

/// Generates a 32-byte URL-safe random token (session or share token).
pub fn random_token() -> Result<String, AppError> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::engine::Engine as _;
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|e| AppError::Internal(format!("random generation failed: {e}")))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// SHA-256 hex digest — what gets stored in the database.
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Hashes a password with Argon2id (salt generated internally by argon2 0.6).
/// CPU-bound work runs on the blocking pool.
pub async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|e| AppError::Internal(format!("password hashing failed: {e}")))
    })
    .await
    .map_err(|e| AppError::Internal(format!("password hashing task failed: {e}")))?
}

/// Verifies a password against a stored PHC string.
pub async fn verify_password(password: String, stored: String) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || {
        let Ok(parsed) = argon2::password_hash::phc::PasswordHash::new(&stored) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
    .await
    .map_err(|e| AppError::Internal(format!("password verification task failed: {e}")))
}

/// Basic password policy: 8+ characters.
pub fn validate_password(password: &str) -> Result<(), AppError> {
    if password.chars().count() < 8 {
        return Err(AppError::Validation(
            "Password must be at least 8 characters.".to_string(),
        ));
    }
    Ok(())
}

/// Minimal email sanity check (full validation happens at delivery time).
pub fn validate_email(email: &str) -> Result<(), AppError> {
    let email = email.trim();
    let looks_valid = email.len() >= 5
        && email.contains('@')
        && !email.starts_with('@')
        && !email.ends_with('@')
        && email.split('@').count() == 2;
    if !looks_valid {
        return Err(AppError::Validation(
            "Please provide a valid email address.".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn argon2_roundtrip() {
        let hash = hash_password("correct horse battery".to_string())
            .await
            .unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(
            verify_password("correct horse battery".to_string(), hash.clone())
                .await
                .unwrap()
        );
        assert!(!verify_password("wrong password".to_string(), hash)
            .await
            .unwrap());
    }

    #[test]
    fn tokens_are_unique_and_url_safe() {
        let a = random_token().unwrap();
        let b = random_token().unwrap();
        assert_ne!(a, b);
        assert!(!a.contains('+') && !a.contains('/') && !a.contains('='));
        assert_eq!(hash_token("abc").len(), 64);
    }

    #[test]
    fn password_policy() {
        assert!(validate_password("short").is_err());
        assert!(validate_password("longenough").is_ok());
    }

    #[test]
    fn email_sanity() {
        assert!(validate_email("a@b.co").is_ok());
        assert!(validate_email("nope").is_err());
        assert!(validate_email("@x.com").is_err());
    }
}
