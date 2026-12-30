// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Live `rustls`-backed RSS/Atom HTTP fetcher with SSRF host validation,
//! zero-redirect policy, and strict response size limits.

use std::io::Read;
use std::net::ToSocketAddrs;
use std::time::Duration;

use ureq::Agent;
use ureq::config::Config;

use crate::error::{TrendsError, TrendsResult};
use crate::feed_parser::{
    RawTrendSignal, is_unsafe_signal_ip, parse_feed_xml, validate_public_signal_url,
};

/// Maximum RSS/Atom XML payload size accepted per fetch (2 MiB).
pub const MAX_FEED_BODY_BYTES: usize = 2 * 1024 * 1024;

/// Live HTTP/HTTPS (`rustls`) RSS/Atom feed fetcher with SSRF protection.
#[derive(Debug, Clone)]
pub struct FeedHttpFetcher {
    agent: Agent,
    max_body_bytes: usize,
    allow_loopback_for_testing: bool,
}

impl Default for FeedHttpFetcher {
    fn default() -> Self {
        Self::new(Duration::from_secs(15), MAX_FEED_BODY_BYTES)
    }
}

impl FeedHttpFetcher {
    /// Creates a production fetcher with SSRF blocking enabled and HTTP redirects disabled.
    #[must_use]
    pub fn new(timeout: Duration, max_body_bytes: usize) -> Self {
        let config = Config::builder()
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        Self {
            agent: Agent::new_with_config(config),
            max_body_bytes: max_body_bytes.max(1024),
            allow_loopback_for_testing: false,
        }
    }

    /// Creates a fetcher that permits loopback `127.0.0.1` URLs strictly for local E2E tests.
    #[must_use]
    pub fn for_loopback_testing(timeout: Duration, max_body_bytes: usize) -> Self {
        let mut fetcher = Self::new(timeout, max_body_bytes);
        fetcher.allow_loopback_for_testing = true;
        fetcher
    }

    /// Fetches an RSS 2.0 or Atom XML feed over HTTP/HTTPS (`rustls`) and parses signals.
    pub fn fetch_feed_signals(
        &self,
        feed_url: &str,
        default_age_hours: u32,
    ) -> TrendsResult<Vec<RawTrendSignal>> {
        if !self.allow_loopback_for_testing || !is_loopback_http(feed_url) {
            validate_public_signal_url(feed_url)?;
            verify_dns_resolves_to_public_ips(feed_url)?;
        }

        let mut response = self
            .agent
            .get(feed_url)
            .header("User-Agent", "CapStudio-Trends/0.1")
            .header("Accept", "application/rss+xml, application/atom+xml, application/xml, text/xml")
            .call()
            .map_err(|e| TrendsError::HttpTransport {
                detail: format!("GET failed: {e}"),
            })?;

        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(TrendsError::HttpTransport {
                detail: format!("feed server returned HTTP {status}"),
            });
        }

        let mut raw = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take((self.max_body_bytes as u64).saturating_add(1))
            .read_to_end(&mut raw)
            .map_err(|e| TrendsError::HttpTransport {
                detail: format!("failed reading feed body: {e}"),
            })?;

        if raw.len() > self.max_body_bytes {
            return Err(TrendsError::HttpTransport {
                detail: format!("feed body exceeded {} byte limit", self.max_body_bytes),
            });
        }

        let xml = String::from_utf8(raw).map_err(|_| TrendsError::InvalidFeedXml {
            reason: "feed payload is not valid UTF-8",
        })?;
        parse_feed_xml(&xml, default_age_hours)
    }
}

fn verify_dns_resolves_to_public_ips(feed_url: &str) -> TrendsResult<()> {
    let trimmed = feed_url.trim();
    let (default_port, rest) = if trimmed.len() >= 8 && trimmed[..8].eq_ignore_ascii_case("https://") {
        (443_u16, &trimmed[8..])
    } else if trimmed.len() >= 7 && trimmed[..7].eq_ignore_ascii_case("http://") {
        (80_u16, &trimmed[7..])
    } else {
        return Err(TrendsError::UnsafeSignalUrl {
            url: trimmed.to_owned(),
        });
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (
            h,
            p.parse::<u16>().map_err(|_| TrendsError::UnsafeSignalUrl {
                url: trimmed.to_owned(),
            })?,
        ),
        None => (authority, default_port),
    };
    let addrs = (host, port)
        .to_socket_addrs()
        .map_err(|e| TrendsError::HttpTransport {
            detail: format!("DNS resolution failed for {host}: {e}"),
        })?;
    let mut resolved_any = false;
    for addr in addrs {
        resolved_any = true;
        if is_unsafe_signal_ip(addr.ip()) {
            return Err(TrendsError::UnsafeSignalUrl {
                url: format!("{trimmed} (resolved non-public IP {})", addr.ip()),
            });
        }
    }
    if !resolved_any {
        return Err(TrendsError::HttpTransport {
            detail: format!("DNS returned zero addresses for {host}"),
        });
    }
    Ok(())
}

fn is_loopback_http(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("http://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = authority
        .split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.');
    matches!(host, "127.0.0.1" | "localhost")
}
