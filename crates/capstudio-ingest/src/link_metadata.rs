// SPDX-License-Identifier: Apache-2.0

//! Zero-Chromium Paste-a-Link HTML metadata extractor with SSRF-safe URL validation.

use serde::{Deserialize, Serialize};

use crate::error::{IngestError, IngestResult};

/// Maximum accepted HTML payload size (`2 MiB` DoS guard).
pub const MAX_HTML_BYTES: usize = 2 * 1024 * 1024;

/// Extracted OpenGraph / HTML metadata for Paste-a-Link promo & Evidence Wall cards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMetadata {
    /// Validated source or canonical URL.
    pub canonical_url: String,
    /// Resolved page title (`og:title` preferred over `<title>`).
    pub title: Option<String>,
    /// Resolved summary description (`og:description` preferred over `meta[name=description]`).
    pub description: Option<String>,
    /// Site / publisher name (`og:site_name`).
    pub site_name: Option<String>,
    /// Preview hero image URL (`og:image`, resolved against base origin if relative).
    pub image_url: Option<String>,
    /// Optional brand theme color hex (`meta[name=theme-color]`).
    pub theme_color: Option<String>,
}

/// Validates that `url` is a public `http://` or `https://` URL and blocks SSRF targets.
pub fn validate_public_http_url(url: &str) -> IngestResult<String> {
    let trimmed = url.trim();
    if trimmed.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(IngestError::UnsafeUrl {
            url: trimmed.to_string(),
            reason: "URL contains ASCII control characters".to_string(),
        });
    }
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| IngestError::UnsafeUrl {
            url: trimmed.to_string(),
            reason: "only http:// and https:// URLs are allowed".to_string(),
        })?;

    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') {
        return Err(IngestError::UnsafeUrl {
            url: trimmed.to_string(),
            reason: "missing host or embedded credentials in URL".to_string(),
        });
    }

    let host = extract_host(authority).to_ascii_lowercase();
    if is_blocked_ssrf_host(&host) {
        return Err(IngestError::UnsafeUrl {
            url: trimmed.to_string(),
            reason: format!("host `{host}` is a loopback or private network address"),
        });
    }

    Ok(trimmed.to_string())
}

/// Extracts OpenGraph, `<title>`, canonical URL, and theme-color metadata from raw HTML without Chromium.
pub fn extract_html_link_metadata(base_url: &str, html: &str) -> IngestResult<LinkMetadata> {
    let validated_base = validate_public_http_url(base_url)?;
    if html.len() > MAX_HTML_BYTES {
        return Err(IngestError::InvalidArgument(format!(
            "HTML document size {} exceeds {MAX_HTML_BYTES} byte cap",
            html.len()
        )));
    }
    if html.trim().is_empty() {
        return Err(IngestError::InvalidArgument(
            "HTML document must not be empty".to_string(),
        ));
    }

    let mut og_title = None;
    let mut og_desc = None;
    let mut meta_desc = None;
    let mut site_name = None;
    let mut og_image = None;
    let mut theme_color = None;
    let mut canonical = None;

    for tag in iter_html_tags(html) {
        let lower_tag = tag.to_ascii_lowercase();
        if lower_tag.starts_with("<meta") {
            let prop = extract_attr(tag, "property").map(|v| v.to_ascii_lowercase());
            let name = extract_attr(tag, "name").map(|v| v.to_ascii_lowercase());
            let content = extract_attr(tag, "content").map(|v| decode_html_entities(&v));

            if let Some(content) = content.filter(|c| !c.trim().is_empty()) {
                match prop.as_deref() {
                    Some("og:title") => og_title = Some(content.clone()),
                    Some("og:description") => og_desc = Some(content.clone()),
                    Some("og:site_name") => site_name = Some(content.clone()),
                    Some("og:image") => og_image = Some(content.clone()),
                    _ => {}
                }
                match name.as_deref() {
                    Some("description") => meta_desc = Some(content.clone()),
                    Some("theme-color") => theme_color = Some(content),
                    _ => {}
                }
            }
        } else if lower_tag.starts_with("<link") {
            let rel = extract_attr(tag, "rel").map(|v| v.to_ascii_lowercase());
            if rel.as_deref() == Some("canonical")
                && let Some(href) = extract_attr(tag, "href")
                && validate_public_http_url(&href).is_ok()
            {
                canonical = Some(href);
            }
        }
    }

    let html_title = extract_title_element(html).map(|t| decode_html_entities(&t));
    let image_url = og_image.and_then(|img| resolve_image_url(&validated_base, &img));

    Ok(LinkMetadata {
        canonical_url: canonical.unwrap_or(validated_base),
        title: og_title.or(html_title),
        description: og_desc.or(meta_desc),
        site_name,
        image_url,
        theme_color,
    })
}

fn iter_html_tags(html: &str) -> Vec<&str> {
    let mut tags = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<'
            && let Some(rel_end) = html[i..].find('>')
        {
            tags.push(&html[i..=i + rel_end]);
            i += rel_end + 1;
            continue;
        }
        i += 1;
    }
    tags
}

fn extract_title_element(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start_open = lower.find("<title")?;
    let after_open = html[start_open..].find('>')? + start_open + 1;
    let end_close = lower[after_open..].find("</title>")? + after_open;
    let inner = html[after_open..end_close].trim();
    if inner.is_empty() {
        None
    } else {
        Some(inner.to_string())
    }
}

fn extract_attr(tag: &str, attr_name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{attr_name}=");
    let mut search_from = 0;
    while let Some(pos) = lower[search_from..].find(&needle) {
        let abs = search_from + pos;
        let boundary_ok = abs == 0
            || tag.as_bytes()[abs - 1].is_ascii_whitespace();
        if !boundary_ok {
            search_from = abs + needle.len();
            continue;
        }
        let val_start = abs + needle.len();
        let rest = tag[val_start..].trim_start();
        if let Some(quoted) = rest.strip_prefix('"') {
            let end = quoted.find('"')?;
            return Some(quoted[..end].to_string());
        }
        if let Some(quoted) = rest.strip_prefix('\'') {
            let end = quoted.find('\'')?;
            return Some(quoted[..end].to_string());
        }
        let end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
            .unwrap_or(rest.len());
        return Some(rest[..end].to_string());
    }
    None
}

fn resolve_image_url(base_url: &str, raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        return validate_public_http_url(trimmed).ok();
    }
    if trimmed.starts_with('/') {
        let scheme_end = base_url.find("://")? + 3;
        let origin_end = base_url[scheme_end..]
            .find('/')
            .map_or(base_url.len(), |idx| scheme_end + idx);
        let combined = format!("{}{trimmed}", &base_url[..origin_end]);
        return validate_public_http_url(&combined).ok();
    }
    None
}

fn decode_html_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn extract_host(authority: &str) -> &str {
    if let Some(rest) = authority.strip_prefix('[') {
        let Some((ip, tail)) = rest.split_once(']') else {
            return "";
        };
        if !tail.is_empty() && !tail.starts_with(':') {
            return "";
        }
        ip
    } else {
        authority.split(':').next().unwrap_or_default()
    }
}

fn is_non_canonical_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.is_empty() || parts.len() > 4 {
        return false;
    }
    let is_hex = |p: &str| p.starts_with("0x") || p.starts_with("0X");
    let all_num = parts.iter().all(|p| {
        !p.is_empty() && (is_hex(p) || p.bytes().all(|b| b.is_ascii_digit()))
    });
    if !all_num {
        return false;
    }
    parts.len() != 4 || parts.iter().any(|p| is_hex(p) || (p.len() > 1 && p.starts_with('0')))
}

fn is_blocked_ssrf_host(host: &str) -> bool {
    let normalized = host.trim_end_matches('.');
    if normalized.is_empty()
        || normalized == "localhost"
        || normalized.ends_with(".localhost")
        || normalized.ends_with(".local")
        || normalized.ends_with(".internal")
    {
        return true;
    }
    if normalized.contains('%') {
        return true;
    }
    if let Ok(ip) = normalized.parse::<std::net::IpAddr>() {
        return is_non_global_ip(ip);
    }
    !normalized.contains('.') || is_non_canonical_ipv4(normalized)
}

fn is_non_global_ip(ip: std::net::IpAddr) -> bool {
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
        std::net::IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_non_global_ip(std::net::IpAddr::V4(mapped));
            }
            let segs = v6.segments();
            let seg0 = segs[0];
            let is_nat64 = segs[0] == 0x0064 && segs[1] == 0xff9b && ((segs[2] == 0 && segs[3] == 0 && segs[4] == 0 && segs[5] == 0) || segs[2] == 0x0001);
            let is_discard = segs[0] == 0x0100 && segs[1] == 0 && segs[2] == 0 && segs[3] == 0;
            let is_benchmark = segs[0] == 0x2001 && segs[1] == 0x0002 && segs[2] == 0;
            let is_site_local = (seg0 & 0xffc0) == 0xfec0;
            let is_6to4 = segs[0] == 0x2002;
            let is_teredo = segs[0] == 0x2001 && segs[1] == 0x0000;
            let is_doc_v6 = segs[0] == 0x2001 && segs[1] == 0x0db8;
            let is_ipv4_compat = segs[0] == 0 && segs[1] == 0 && segs[2] == 0 && segs[3] == 0 && segs[4] == 0 && segs[5] == 0;
            v6.is_loopback()
                || is_ipv4_compat
                || v6.is_unspecified()
                || v6.is_multicast()
                || (seg0 & 0xfe00) == 0xfc00
                || (seg0 & 0xffc0) == 0xfe80
                || is_site_local
                || is_nat64
                || is_discard
                || is_benchmark
                || is_6to4
                || is_teredo
                || is_doc_v6
        }
    }
}

#[cfg(test)]
mod hardening_tests {
    use super::*;

    #[test]
    fn rejects_oversized_html_and_iana_non_global_ssrf_targets() {
        let oversized = "a".repeat(MAX_HTML_BYTES + 1);
        assert!(extract_html_link_metadata("https://example.com", &oversized).is_err());

        for blocked in [
            "http://0X7f000001/",
            "http://192.0.0.1/",
            "http://192.0.2.10/",
            "http://198.18.0.1/",
            "http://198.51.100.5/",
            "http://203.0.113.7/",
            "http://240.0.0.1/",
            "http://[2001:db8::1]/",
        ] {
            assert!(
                validate_public_http_url(blocked).is_err(),
                "expected SSRF guard to reject {blocked}"
            );
        }
        assert!(is_non_canonical_ipv4("0X7f.0.0.1"));
    }
}
