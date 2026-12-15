//! SSRF-safe product page fetcher (ARCHITECTURE.md §4.1).
//!
//! - Only `http://` / `https://` schemes; URLs with embedded credentials are
//!   rejected.
//! - Hostname is resolved via DNS **before** connecting; every resolved IP is
//!   checked against the private/reserved blocklist, and the connection is
//!   pinned to the validated addresses (defeats DNS-rebinding TOCTOU).
//! - Every redirect hop is re-validated (max 3 redirects).
//! - 8s connect timeout, overall timeout cap, response body capped at 2 MB.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs},
    time::Duration,
};

use crate::{config::Config, error::AppError};
use url::Url;

/// Result of a successful fetch.
pub struct FetchedPage {
    pub final_url: String,
    pub body: String,
}

/// Fetches a product page with full SSRF protections. A dedicated HTTP
/// client is built per hop because reqwest 0.13 pins DNS resolution at the
/// client level (`ClientBuilder::resolve_to_addrs`) — this both validates
/// every resolved IP and pins the connection to it, defeating DNS
/// rebinding.
pub async fn fetch_page(cfg: &Config, raw_url: &str) -> Result<FetchedPage, AppError> {
    let mut current = parse_public_url(raw_url)?;

    for _ in 0..=cfg.fetch_max_redirects {
        let addrs = resolve_and_validate(&current).await?;
        let host = current.host_str().unwrap_or_default().to_string();

        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&host, &addrs)
            .connect_timeout(Duration::from_secs(cfg.fetch_connect_timeout_secs))
            .timeout(Duration::from_secs(cfg.fetch_total_timeout_secs))
            .build()
            .map_err(|e| AppError::Internal(format!("HTTP client build failed: {e}")))?;

        let response = client
            .get(current.as_str())
            .header("accept", "text/html,application/xhtml+xml")
            .header(
                "user-agent",
                "Mozilla/5.0 (compatible; ProductMendBot/1.0; +https://productmend.app)",
            )
            .send()
            .await
            .map_err(|e| AppError::FetchFailed(format!("Request to target site failed: {e}")))?;

        let status = response.status().as_u16();

        if (300..400).contains(&status) {
            let location = response
                .headers()
                .get("location")
                .and_then(|value| value.to_str().ok())
                .map(|location| location.to_string());
            let Some(location) = location else {
                return Err(AppError::FetchFailed(
                    "Target site returned a redirect without a location.".to_string(),
                ));
            };
            let next = current.join(&location).map_err(|_| {
                AppError::FetchFailed(
                    "Target site returned an invalid redirect location.".to_string(),
                )
            })?;
            current = parse_public_url(next.as_str())?;
            continue;
        }

        if status >= 400 {
            // Stores commonly answer bots with 403/429/503 — point the visitor
            // at the paste-HTML path instead of a dead end.
            let hint = if matches!(status, 401 | 403 | 429 | 503) {
                " This store blocks automated requests — use the \"paste the page HTML\" option instead."
            } else {
                ""
            };
            return Err(AppError::FetchFailed(format!(
                "Target site responded with HTTP {status}.{hint}"
            )));
        }

        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !content_type.is_empty()
            && !content_type.contains("text/html")
            && !content_type.contains("application/xhtml")
            && !content_type.contains("text/plain")
        {
            return Err(AppError::Validation(format!(
                "Target URL returned '{content_type}', not an HTML page."
            )));
        }

        let body = read_capped(response, cfg.fetch_max_body_bytes).await?;
        return Ok(FetchedPage {
            final_url: current.to_string(),
            body,
        });
    }

    Err(AppError::FetchFailed(
        "Target site exceeded the maximum number of redirects (3).".to_string(),
    ))
}

/// Parses and validates the URL itself: scheme and embedded credentials.
fn parse_public_url(raw: &str) -> Result<Url, AppError> {
    let url = Url::parse(raw.trim())
        .map_err(|_| AppError::Validation("Please provide a valid absolute URL.".to_string()))?;

    match url.scheme() {
        "http" | "https" => {}
        other => {
            return Err(AppError::Validation(format!(
                "Unsupported URL scheme '{other}'. Only http and https are allowed."
            )))
        }
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::Validation(
            "URLs with embedded credentials are not allowed.".to_string(),
        ));
    }
    if url.host_str().is_none() {
        return Err(AppError::Validation(
            "URL must include a hostname.".to_string(),
        ));
    }
    Ok(url)
}

/// Resolves the hostname (off the async runtime — `to_socket_addrs` blocks)
/// and validates every resulting IP against the private/reserved list.
/// Returns the validated socket addresses to pin the connection to.
async fn resolve_and_validate(url: &Url) -> Result<Vec<SocketAddr>, AppError> {
    let host = url.host_str().unwrap_or_default().to_string();
    let port = url.port_or_known_default().unwrap_or(80);
    let host_for_resolve = host.trim_matches(|c| c == '[' || c == ']').to_string();

    let addrs = tokio::task::spawn_blocking(move || {
        let mut resolved: Vec<SocketAddr> = Vec::new();
        match (host_for_resolve.as_str(), port).to_socket_addrs() {
            Ok(iterator) => {
                for addr in iterator {
                    resolved.push(addr);
                }
                Ok(resolved)
            }
            Err(e) => Err(e),
        }
    })
    .await
    .map_err(|e| AppError::Internal(format!("DNS resolution task failed: {e}")))?
    .map_err(|e| {
        AppError::FetchFailed(format!(
            "Could not resolve the product page hostname ({host}): {e}"
        ))
    })?;

    if addrs.is_empty() {
        return Err(AppError::FetchFailed(
            "The product page hostname did not resolve to any address.".to_string(),
        ));
    }
    // Reject the whole hostname if ANY resolved address is private/reserved —
    // this blocks DNS-rebinding attacks that mix public and private records.
    for addr in &addrs {
        if !is_public_ip(addr.ip()) {
            tracing::warn!(ip = %addr.ip(), host, "blocking SSRF attempt against private address");
            return Err(AppError::Validation(
                "Product page URLs must point to public websites — private or internal \
                 addresses are not allowed."
                    .to_string(),
            ));
        }
    }
    Ok(addrs)
}

/// True when the IP is globally routable. Rejects loopback, RFC1918 private,
/// link-local / cloud metadata (169.254.0.0/16), CGNAT (100.64.0.0/10),
/// unique-local IPv6 (fc00::/7), IPv6 link-local (fe80::/10), unspecified,
/// multicast, broadcast, and IPv4-mapped IPv6 equivalents.
pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_public_v4(mapped);
            }
            if v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() {
                return false;
            }
            let segments = v6.segments();
            // Unique local fc00::/7
            if (segments[0] & 0xfe00) == 0xfc00 {
                return false;
            }
            // Link local fe80::/10
            if (segments[0] & 0xffc0) == 0xfe80 {
                return false;
            }
            true
        }
    }
}

fn is_public_v4(v4: Ipv4Addr) -> bool {
    if v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        || v4.is_documentation()
    {
        return false;
    }
    let octets = v4.octets();
    // CGNAT 100.64.0.0/10
    !(octets[0] == 100 && (octets[1] & 0xc0) == 64)
}

/// Reads the response body as lossy UTF-8, hard-capped at `max_bytes`.
async fn read_capped(response: reqwest::Response, max_bytes: usize) -> Result<String, AppError> {
    let mut response = response;
    let mut body: Vec<u8> = Vec::with_capacity(64 * 1024);
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| AppError::FetchFailed(format!("Reading target page failed: {e}")))?
    {
        if body.len() + chunk.len() > max_bytes {
            return Err(AppError::PayloadTooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_http_schemes() {
        assert!(parse_public_url("ftp://example.com/page").is_err());
        assert!(parse_public_url("file:///etc/passwd").is_err());
        assert!(parse_public_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn rejects_embedded_credentials() {
        assert!(parse_public_url("https://user:pass@example.com/product").is_err());
        assert!(parse_public_url("http://user@example.com/product").is_err());
    }

    #[test]
    fn rejects_relative_and_malformed_urls() {
        assert!(parse_public_url("/products/123").is_err());
        assert!(parse_public_url("not a url").is_err());
        assert!(parse_public_url("").is_err());
    }

    #[test]
    fn accepts_valid_public_https_urls() {
        let url = parse_public_url("https://store.example.com/products/123?variant=1").unwrap();
        assert_eq!(url.host_str(), Some("store.example.com"));
        assert_eq!(url.scheme(), "https");
    }

    #[test]
    fn blocks_private_and_reserved_ipv4() {
        let blocked = [
            "127.0.0.1",       // loopback
            "10.0.0.5",        // RFC1918
            "172.16.1.1",      // RFC1918
            "192.168.1.1",     // RFC1918
            "169.254.169.254", // cloud metadata
            "100.64.0.1",      // CGNAT
            "0.0.0.0",         // unspecified
            "255.255.255.255", // broadcast
            "224.0.0.1",       // multicast
        ];
        for ip in blocked {
            let ip: IpAddr = ip.parse().unwrap();
            assert!(!is_public_ip(ip), "{ip} must be blocked");
        }
    }

    #[test]
    fn blocks_private_and_reserved_ipv6() {
        let blocked = [
            "::1",                    // loopback
            "fe80::1",                // link-local
            "fc00::1",                // unique local
            "fd12:3456::1",           // unique local
            "::ffff:127.0.0.1",       // IPv4-mapped loopback
            "::ffff:169.254.169.254", // IPv4-mapped metadata
        ];
        for ip in blocked {
            let ip: IpAddr = ip.parse().unwrap();
            assert!(!is_public_ip(ip), "{ip} must be blocked");
        }
    }

    #[test]
    fn allows_public_ips() {
        let allowed = [
            "93.184.216.34", // example.com
            "1.1.1.1",
            "8.8.8.8",
            "2606:4700:4700::1111", // public IPv6 (Cloudflare DNS)
        ];
        for ip in allowed {
            let ip: IpAddr = ip.parse().unwrap();
            assert!(is_public_ip(ip), "{ip} must be allowed");
        }
    }
}
