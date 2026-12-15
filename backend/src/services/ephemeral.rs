//! Ephemeral HMAC-signed share tokens for anonymous free audits.
//!
//! Anonymous audits have no workspace or user, so they cannot use the
//! DB-backed `audit_shares` table (whose schema requires both). Instead the
//! free audit returns a stateless token: `base64url(audit_id|expiry).hmac`,
//! verifiable without storage and expiring after 24 hours.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::engine::Engine as _;
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::error::AppError;

type HmacSha256 = Hmac<Sha256>;

/// How long an ephemeral free-audit link stays valid.
const TOKEN_TTL_SECS: u64 = 24 * 60 * 60;

/// Signs an audit id into an ephemeral public token.
pub fn sign(secret: &str, audit_id: &str) -> String {
    let expiry = now_unix() + TOKEN_TTL_SECS;
    let payload = format!("{audit_id}|{expiry}");
    let mac = mac(secret, payload.as_bytes());
    format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(payload),
        URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
    )
}

/// Verifies an ephemeral token, returning the audit id if valid and
/// unexpired.
pub fn verify(secret: &str, token: &str) -> Result<String, AppError> {
    let (payload_b64, mac_b64) = token.split_once('.').ok_or_else(|| {
        AppError::NotFound("This share link is invalid or has expired.".to_string())
    })?;

    let payload = URL_SAFE_NO_PAD.decode(payload_b64).map_err(|_| {
        AppError::NotFound("This share link is invalid or has expired.".to_string())
    })?;
    let mac_bytes = URL_SAFE_NO_PAD.decode(mac_b64).map_err(|_| {
        AppError::NotFound("This share link is invalid or has expired.".to_string())
    })?;

    let verifier = mac(secret, &payload);
    verifier.verify_slice(&mac_bytes).map_err(|_| {
        AppError::NotFound("This share link is invalid or has expired.".to_string())
    })?;

    let payload = String::from_utf8(payload).map_err(|_| {
        AppError::NotFound("This share link is invalid or has expired.".to_string())
    })?;
    let (audit_id, expiry) = payload.split_once('|').ok_or_else(|| {
        AppError::NotFound("This share link is invalid or has expired.".to_string())
    })?;

    if expiry.parse::<u64>().unwrap_or(0) < now_unix() {
        return Err(AppError::NotFound(
            "This share link has expired. Run a fresh audit to get a new one.".to_string(),
        ));
    }
    Ok(audit_id.to_string())
}

fn mac(secret: &str, payload: &[u8]) -> HmacSha256 {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(secret.as_bytes())
        .expect("HMAC-SHA256 accepts any key length");
    mac.update(payload);
    mac
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_valid_token() {
        let token = sign("secret", "01ARZ3NDEKTSV4RRFFQ69G5FAV");
        assert_eq!(
            verify("secret", &token).unwrap(),
            "01ARZ3NDEKTSV4RRFFQ69G5FAV"
        );
    }

    #[test]
    fn wrong_secret_rejected() {
        let token = sign("secret-a", "01ARZ3NDEKTSV4RRFFQ69G5FAV");
        assert!(verify("secret-b", &token).is_err());
    }

    #[test]
    fn tampered_payload_rejected() {
        let token = sign("secret", "01ARZ3NDEKTSV4RRFFQ69G5FAV");
        let (payload, mac) = token.split_once('.').unwrap();
        // Swap in a different audit id without re-signing.
        let forged = format!("MDFBUlozaGlzac4xNzYwMDAwMDAwMHw{}.{}", payload, mac);
        assert!(verify("secret", &forged).is_err());
    }
}
