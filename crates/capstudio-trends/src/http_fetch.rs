// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Live `rustls`-backed RSS/Atom HTTP fetcher with SSRF host validation,
//! DNS-pinning anti-rebinding resolver, zero-redirect policy, and strict response size limits.

use std::io::Read;
use std::time::Duration;

use ureq::Agent;
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

use crate::error::{TrendsError, TrendsResult};
use crate::feed_parser::{
    RawTrendSignal, is_unsafe_signal_ip, parse_feed_xml, validate_public_signal_url,
};

/// Maximum RSS/Atom XML payload size accepted per fetch (2 MiB).
pub const MAX_FEED_BODY_BYTES: usize = 2 * 1024 * 1024;

/// Custom `ureq` resolver that validates every resolved IP once and returns the
/// pinned socket addresses directly to the TCP connector, preventing DNS rebinding (TOCTOU).
#[derive(Debug, Clone, Copy)]
pub(crate) struct PublicIpPinningResolver {
    allow_loopback_for_testing: bool,
}

impl Resolver for PublicIpPinningResolver {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let resolved = DefaultResolver::default().resolve(uri, config, timeout)?;
        if resolved.is_empty() {
            return Err(ureq::Error::HostNotFound);
        }
        let allow_loopback = self.allow_loopback_for_testing && is_loopback_uri(uri);
        if !allow_loopback {
            for addr in &resolved {
                if is_unsafe_signal_ip(addr.ip()) {
                    return Err(ureq::Error::Io(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        format!("SSRF_BLOCKED_NON_PUBLIC_IP: {}", addr.ip()),
                    )));
                }
            }
        }
        Ok(resolved)
    }
}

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
        Self::build(timeout, max_body_bytes, false)
    }

    /// Creates a fetcher that permits loopback `127.0.0.1` URLs strictly for local E2E tests.
    #[must_use]
    pub fn for_loopback_testing(timeout: Duration, max_body_bytes: usize) -> Self {
        Self::build(timeout, max_body_bytes, true)
    }

    fn build(timeout: Duration, max_body_bytes: usize, allow_loopback_for_testing: bool) -> Self {
        let config = Config::builder()
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        let resolver = PublicIpPinningResolver {
            allow_loopback_for_testing,
        };
        let agent = Agent::with_parts(config, DefaultConnector::default(), resolver);
        Self {
            agent,
            max_body_bytes: max_body_bytes.max(1024),
            allow_loopback_for_testing,
        }
    }

    /// Fetches an RSS 2.0 or Atom XML feed over HTTP/HTTPS (`rustls`) and parses signals.
    pub fn fetch_feed_signals(
        &self,
        feed_url: &str,
        default_age_hours: u32,
    ) -> TrendsResult<Vec<RawTrendSignal>> {
        if !self.allow_loopback_for_testing || !is_loopback_http(feed_url) {
            validate_public_signal_url(feed_url)?;
        }

        let mut response = self
            .agent
            .get(feed_url)
            .header("User-Agent", "CapStudio-Trends/0.1")
            .header("Accept", "application/rss+xml, application/atom+xml, application/xml, text/xml")
            .call()
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("SSRF_BLOCKED_NON_PUBLIC_IP") {
                    TrendsError::UnsafeSignalUrl {
                        url: format!("{feed_url} ({msg})"),
                    }
                } else {
                    TrendsError::HttpTransport {
                        detail: format!("GET failed: {msg}"),
                    }
                }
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

fn is_loopback_uri(uri: &Uri) -> bool {
    let scheme_ok = uri
        .scheme_str()
        .is_some_and(|s| s.eq_ignore_ascii_case("http"));
    let host_ok = uri.host().is_some_and(|h| {
        let trimmed = h.trim_end_matches('.');
        trimmed.eq_ignore_ascii_case("127.0.0.1") || trimmed.eq_ignore_ascii_case("localhost")
    });
    scheme_ok && host_ok
}

fn is_loopback_http(url: &str) -> bool {
    if url.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return false;
    }
    let lower = url.trim().to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("http://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') {
        return false;
    }
    let host = authority
        .split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.');
    matches!(host, "127.0.0.1" | "localhost")
}
