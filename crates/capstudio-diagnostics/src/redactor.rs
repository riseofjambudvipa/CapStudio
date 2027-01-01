// SPDX-License-Identifier: Apache-2.0

//! Local secret, OS home path, email, and project-title redactor enforcing ADR-004 privacy.

use serde::{Deserialize, Serialize};

/// Output of a local redaction pass with an exact count of scrubbed sensitive tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactionAudit {
    pub redacted_text: String,
    pub redaction_count: usize,
}

/// Deterministic privacy redactor scrubbing API keys, Bearer tokens, OS user paths, emails,
/// and user-supplied project titles before any diagnostic bundle is previewed or exported.
#[derive(Debug, Default, Clone)]
pub struct DiagnosticRedactor {
    extra_sensitive_phrases: Vec<String>,
}

impl DiagnosticRedactor {
    /// Creates a default `DiagnosticRedactor`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an additional user-specific phrase (such as an active project title)
    /// that must always be scrubbed from exported logs.
    #[must_use]
    pub fn with_sensitive_phrase(mut self, phrase: impl Into<String>) -> Self {
        let p = phrase.into();
        if !p.trim().is_empty() {
            self.extra_sensitive_phrases.push(p);
        }
        self
    }

    /// Runs full token- and phrase-level redaction over `input`.
    #[must_use]
    pub fn redact(&self, input: &str) -> RedactionAudit {
        let mut working = input.to_owned();
        let mut redaction_count = 0_usize;

        for phrase in &self.extra_sensitive_phrases {
            let matches = working.matches(phrase.as_str()).count();
            if matches > 0 {
                working = working.replace(phrase.as_str(), "[REDACTED_PROJECT]");
                redaction_count += matches;
            }
        }

        let mut out = String::with_capacity(working.len());
        let mut token_start: Option<usize> = None;
        let mut prev_was_bearer = false;

        for (idx, ch) in working.char_indices() {
            if ch.is_whitespace() {
                if let Some(start) = token_start.take() {
                    let token = &working[start..idx];
                    let (replaced, is_bearer) =
                        push_redacted_token(&mut out, token, prev_was_bearer);
                    if replaced {
                        redaction_count += 1;
                    }
                    prev_was_bearer = is_bearer;
                }
                out.push(ch);
            } else if token_start.is_none() {
                token_start = Some(idx);
            }
        }
        if let Some(start) = token_start {
            let token = &working[start..];
            let (replaced, _) = push_redacted_token(&mut out, token, prev_was_bearer);
            if replaced {
                redaction_count += 1;
            }
        }

        RedactionAudit {
            redacted_text: out,
            redaction_count,
        }
    }
}

fn push_redacted_token(out: &mut String, token: &str, prev_was_bearer: bool) -> (bool, bool) {
    if prev_was_bearer {
        out.push_str("[REDACTED]");
        return (true, false);
    }

    let b_norm = token.trim_matches(|c: char| matches!(c, '"' | '\'')).to_ascii_lowercase();
    if b_norm == "bearer" || b_norm.ends_with(":bearer") || b_norm.ends_with("=bearer") {
        out.push_str(token);
        return (false, true);
    }

    if token.contains('?') || token.contains('#') || (token.contains("://") && token.contains('@')) {
        let mut changed = false;
        let mut rebuilt = String::with_capacity(token.len());
        let (base, query_sep, query_opt) = match token.find(['?', '#']) {
            Some(idx) => (&token[..idx], &token[idx..idx + 1], Some(&token[idx + 1..])),
            None => (token, "", None),
        };
        if let Some((scheme_user, host_rest)) = base.rsplit_once('@')
            && scheme_user.contains("://")
            && let Some((scheme_or_user, cred)) = scheme_user.rsplit_once(':')
            && !cred.is_empty()
        {
            rebuilt.push_str(scheme_or_user);
            rebuilt.push_str(":[REDACTED]@");
            rebuilt.push_str(host_rest);
            changed = true;
        } else if is_sensitive_token(base) || is_email_token(base) {
            rebuilt.push_str("[REDACTED]");
            changed = true;
        } else if let Some((bp, bv)) = base.rsplit_once('=').or_else(|| base.rsplit_once(':'))
            && !bp.is_empty()
            && (is_sensitive_token(bv) || is_email_token(bv))
        {
            rebuilt.push_str(bp);
            rebuilt.push(if base.as_bytes().get(bp.len()) == Some(&b'=') { '=' } else { ':' });
            rebuilt.push_str("[REDACTED]");
            changed = true;
        } else {
            rebuilt.push_str(base);
        }
        if let Some(query) = query_opt {
            rebuilt.push_str(query_sep);
            for (idx, pair) in query.split(['&', '#', ';']).enumerate() {
                if idx > 0 {
                    rebuilt.push('&');
                }
                if let Some((k, v)) = pair.split_once('=')
                    && (!v.is_empty() && (is_sensitive_key_name(k) || is_sensitive_token(v) || is_email_token(v)))
                {
                    rebuilt.push_str(k);
                    rebuilt.push_str("=[REDACTED]");
                    changed = true;
                } else {
                    rebuilt.push_str(pair);
                }
            }
        }
        if changed {
            out.push_str(&rebuilt);
            return (true, false);
        }
    }

    for sep in ['=', ':'] {
        if let Some((prefix, value)) = token.rsplit_once(sep)
            && !prefix.is_empty()
            && !value.is_empty()
            && (is_sensitive_key_name(prefix) || is_sensitive_token(value) || is_email_token(value))
        {
            out.push_str(prefix);
            out.push(sep);
            out.push_str("[REDACTED]");
            return (true, false);
        }
    }

    if is_email_token(token) {
        out.push_str("[REDACTED_EMAIL]");
        return (true, false);
    }

    if is_sensitive_token(token) {
        out.push_str("[REDACTED]");
        return (true, false);
    }

    out.push_str(token);
    (false, false)
}

fn is_sensitive_token(token: &str) -> bool {
    let trimmed = token.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '{' | '}' | '[' | ']' | '<' | '>'));
    let lower = trimmed.to_ascii_lowercase();
    let stripped = lower
        .strip_prefix("file://localhost")
        .or_else(|| lower.strip_prefix("file://"))
        .unwrap_or(&lower);
    let stripped = stripped
        .strip_prefix('/')
        .filter(|rest| is_windows_user_path(rest))
        .unwrap_or(stripped);
    trimmed.starts_with("sk-or-")
        || trimmed.starts_with("sk-")
        || trimmed.starts_with("sk_live_")
        || trimmed.starts_with("rk_live_")
        || trimmed.starts_with("ghp_")
        || trimmed.starts_with("gho_")
        || trimmed.starts_with("ghs_")
        || trimmed.starts_with("github_pat_")
        || trimmed.starts_with("glpat-")
        || trimmed.starts_with("hf_")
        || trimmed.starts_with("AKIA")
        || trimmed.starts_with("ASIA")
        || trimmed.starts_with("AIza")
        || trimmed.starts_with("ya29.")
        || trimmed.starts_with("eyJ")
        || trimmed.starts_with("gsk_")
        || trimmed.starts_with("xoxb-")
        || trimmed.starts_with("xoxp-")
        || trimmed.starts_with("-----BEGIN")
        || stripped.starts_with("/home/")
        || stripped.starts_with("/users/")
        || is_windows_user_path(stripped)
}

fn is_windows_user_path(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    bytes.len() >= 9
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (lower[2..].starts_with("\\users\\") || lower[2..].starts_with("/users/"))
}

fn is_email_token(token: &str) -> bool {
    let trimmed = token.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '<' | '>'));
    if let Some((local, domain)) = trimmed.split_once('@') {
        !local.is_empty()
            && !domain.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
            && !local.contains('@')
            && !domain.contains('@')
    } else {
        false
    }
}

fn is_sensitive_key_name(key: &str) -> bool {
    let k = key
        .trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '{' | '}' | '[' | ']'))
        .to_ascii_lowercase();
    matches!(
        k.as_str(),
        "api_key" | "api-key" | "apikey" | "access_token" | "access-token"
            | "token" | "secret" | "password" | "passwd" | "auth" | "authorization"
    )
}
