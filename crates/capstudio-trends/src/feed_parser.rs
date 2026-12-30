// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust RSS 2.0 and Atom 1.0 feed parser with SSRF/XSS URL validation.

use serde::{Deserialize, Serialize};

use crate::error::{TrendsError, TrendsResult};

/// Source format of an ingested web trend signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignalSourceKind {
    Rss,
    Atom,
    WebSignal,
}

/// Raw trend signal extracted from an RSS/Atom feed or web signal payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawTrendSignal {
    pub title: String,
    pub source_url: String,
    pub summary: String,
    /// Approximate age in hours (`0` = breaking right now).
    pub age_hours: u32,
    pub source_kind: SignalSourceKind,
}

/// Validates that a signal URL is public `http://` or `https://` and blocks loopback/private SSRF hosts.
pub fn validate_public_signal_url(url: &str) -> TrendsResult<()> {
    let trimmed = url.trim();
    if trimmed.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(TrendsError::UnsafeSignalUrl { url: trimmed.to_owned() });
    }
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .ok_or_else(|| TrendsError::UnsafeSignalUrl {
            url: trimmed.to_owned(),
        })?;

    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') || authority.starts_with('[') {
        return Err(TrendsError::UnsafeSignalUrl {
            url: trimmed.to_owned(),
        });
    }
    let host = authority
        .split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.');

    if is_unsafe_signal_host(host) {
        return Err(TrendsError::UnsafeSignalUrl {
            url: trimmed.to_owned(),
        });
    }

    Ok(())
}

fn is_unsafe_signal_host(host: &str) -> bool {
    if host.is_empty()
        || !host.contains('.')
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
    {
        return true;
    }
    if is_non_canonical_ipv4_literal(host) {
        return true;
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return is_unsafe_signal_ip(ip);
    }
    false
}

/// Returns true if a resolved IP address belongs to a private, loopback, link-local,
/// metadata, reserved, or IPv6 range disallowed for outbound RSS/Atom fetches.
pub(crate) fn is_unsafe_signal_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_multicast()
                || v4.is_broadcast()
                || (a == 100 && (64..=127).contains(&b))
                || (a == 192 && b == 0 && (c == 0 || c == 2))
                || (a == 198 && (b == 18 || b == 19))
                || (a == 198 && b == 51 && c == 100)
                || (a == 203 && b == 0 && c == 113)
                || a >= 240
        }
        std::net::IpAddr::V6(_) => true,
    }
}

fn is_non_canonical_ipv4_literal(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.is_empty() || parts.len() > 4 {
        return false;
    }
    let all_numeric_like = parts.iter().all(|p| {
        !p.is_empty()
            && (p.starts_with("0x")
                || p.starts_with("0X")
                || p.bytes().all(|b| b.is_ascii_digit()))
    });
    if !all_numeric_like {
        return false;
    }
    if parts.len() != 4 {
        return true;
    }
    parts.iter().any(|p| {
        p.starts_with("0x")
            || p.starts_with("0X")
            || (p.len() > 1 && p.starts_with('0'))
    })
}

/// Parses an RSS 2.0 (`<item>`) or Atom 1.0 (`<entry>`) XML document into validated `RawTrendSignal`s.
pub fn parse_feed_xml(xml: &str, default_age_hours: u32) -> TrendsResult<Vec<RawTrendSignal>> {
    let trimmed = xml.trim();
    if trimmed.is_empty() || !trimmed.contains('<') {
        return Err(TrendsError::InvalidFeedXml {
            reason: "feed payload is empty or not XML",
        });
    }

    let (block_tag, source_kind) = if trimmed.contains("<item>") || trimmed.contains("<item ") {
        ("item", SignalSourceKind::Rss)
    } else if trimmed.contains("<entry>") || trimmed.contains("<entry ") {
        ("entry", SignalSourceKind::Atom)
    } else {
        return Err(TrendsError::InvalidFeedXml {
            reason: "no RSS <item> or Atom <entry> elements found",
        });
    };

    let open_prefix = format!("<{block_tag}");
    let close_tag = format!("</{block_tag}>");

    const MAX_FEED_ITEMS: usize = 256;
    let mut signals = Vec::new();
    let mut cursor = trimmed;

    while let Some(start_idx) = cursor.find(&open_prefix) {
        if signals.len() >= MAX_FEED_ITEMS {
            return Err(TrendsError::InvalidFeedXml {
                reason: "feed exceeds maximum item limit (256)",
            });
        }
        let after_open = &cursor[start_idx..];
        let Some(end_idx) = after_open.find(&close_tag) else {
            return Err(TrendsError::InvalidFeedXml {
                reason: "unclosed feed item/entry element",
            });
        };
        let block = &after_open[..end_idx];

        let title = extract_tag_text(block, "title").unwrap_or_default();
        let summary = extract_tag_text(block, "description")
            .or_else(|| extract_tag_text(block, "summary"))
            .unwrap_or_default();
        let source_url = match source_kind {
            SignalSourceKind::Rss => extract_tag_text(block, "link").unwrap_or_default(),
            SignalSourceKind::Atom => extract_atom_link_href(block)
                .or_else(|| extract_tag_text(block, "link"))
                .unwrap_or_default(),
            SignalSourceKind::WebSignal => String::new(),
        };

        if title.trim().is_empty() {
            return Err(TrendsError::EmptyTopicTitle);
        }
        validate_public_signal_url(&source_url)?;

        signals.push(RawTrendSignal {
            title,
            source_url,
            summary,
            age_hours: default_age_hours,
            source_kind,
        });

        cursor = &after_open[end_idx + close_tag.len()..];
    }

    if signals.is_empty() {
        return Err(TrendsError::InvalidFeedXml {
            reason: "parsed zero valid feed items",
        });
    }

    Ok(signals)
}

fn extract_tag_text(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut search = block;
    let rest = loop {
        let pos = search.find(&open)?;
        let candidate = &search[pos + open.len()..];
        let next_ch = candidate.chars().next()?;
        if next_ch == '>' || next_ch.is_ascii_whitespace() {
            break candidate;
        }
        search = candidate;
    };
    let gt = rest.find('>')?;
    let content_and_after = &rest[gt + 1..];
    let end = content_and_after.find(&close)?;
    let raw = content_and_after[..end].trim();
    let unwrapped = raw
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw);
    Some(decode_xml_entities(unwrapped.trim()))
}

fn extract_atom_link_href(block: &str) -> Option<String> {
    let start = block.find("<link")?;
    let rest = &block[start..];
    let end = rest.find('>')?;
    let tag_slice = &rest[..end];
    let href_pos = tag_slice.find("href=")?;
    let after_eq = &tag_slice[href_pos + 5..];
    let quote = after_eq.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let inner = &after_eq[1..];
    let close_quote = inner.find(quote)?;
    Some(decode_xml_entities(&inner[..close_quote]))
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}
