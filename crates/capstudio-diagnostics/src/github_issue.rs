// SPDX-License-Identifier: Apache-2.0

//! Pre-filled GitHub Issue URL exporter with strict slug validation and browser URL length cap.

use crate::error::{DiagnosticsError, DiagnosticsResult};
use crate::report_builder::AnonymousBugReport;

/// Safe cross-browser URL length ceiling for pre-filled GitHub Issue links.
pub const MAX_GITHUB_ISSUE_URL_LEN: usize = 7_500;

/// Builds a pre-filled `https://github.com/<owner>/<repo>/issues/new?...` URL from a
/// user-consented `AnonymousBugReport`. Never transmits network requests automatically.
pub fn build_prefilled_github_issue_url(
    repo_slug: &str,
    report: &AnonymousBugReport,
    labels: &[&str],
) -> DiagnosticsResult<String> {
    validate_repo_slug(repo_slug)?;
    let full_body = report.render_markdown_body()?;

    let base = format!("https://github.com/{repo_slug}/issues/new");
    let encoded_title = percent_encode_query(&report.title);
    let encoded_labels = if labels.is_empty() {
        String::new()
    } else {
        format!("&labels={}", percent_encode_query(&labels.join(",")))
    };

    let prefix = format!("{base}?title={encoded_title}{encoded_labels}&body=");
    let encoded_body = percent_encode_query(&full_body);

    if prefix.len() + encoded_body.len() <= MAX_GITHUB_ISSUE_URL_LEN {
        return Ok(format!("{prefix}{encoded_body}"));
    }

    // Truncate cleanly on a UTF-8 char boundary and append notice.
    let notice = "\n\n[Truncated for URL length — attach the locally exported redacted bundle]";
    let encoded_notice = percent_encode_query(notice);
    let budget = MAX_GITHUB_ISSUE_URL_LEN.saturating_sub(prefix.len() + encoded_notice.len());

    let mut truncated_encoded = String::with_capacity(budget);
    for ch in full_body.chars() {
        let mut buf = [0_u8; 4];
        let enc = percent_encode_query(ch.encode_utf8(&mut buf));
        if truncated_encoded.len() + enc.len() > budget {
            break;
        }
        truncated_encoded.push_str(&enc);
    }

    Ok(format!("{prefix}{truncated_encoded}{encoded_notice}"))
}

fn validate_repo_slug(slug: &str) -> DiagnosticsResult<()> {
    let mut parts = slug.split('/');
    let owner = parts.next().unwrap_or_default();
    let repo = parts.next().unwrap_or_default();
    if parts.next().is_some() || !is_valid_github_segment(owner) || !is_valid_github_segment(repo) {
        return Err(DiagnosticsError::InvalidRepositorySlug {
            slug: slug.to_owned(),
        });
    }
    Ok(())
}

fn is_valid_github_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && segment
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// RFC 3986 percent-encoder for URL query parameters.
#[must_use]
pub fn percent_encode_query(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &byte in input.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0F) as usize] as char);
        }
    }
    out
}
