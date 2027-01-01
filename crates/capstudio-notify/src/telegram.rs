// SPDX-License-Identifier: Apache-2.0

//! Telegram Bot API preview card builder and strict Approve/Reject inline callback verifier.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{NotifyError, NotifyResult};

/// Telegram Bot API hard limit on `callback_data` UTF-8 byte length.
pub const TELEGRAM_MAX_CALLBACK_BYTES: usize = 64;

/// Maximum `job_id` length leaving room for `"capstudio:approve:"` (18 bytes) <= 64 bytes.
pub const MAX_APPROVAL_JOB_ID_LEN: usize = 44;

/// Draft render summary sent to the creator for human-in-the-loop approval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalPreviewMessage {
    pub job_id: String,
    pub title: String,
    pub duration_sec: u32,
    pub target_platforms: Vec<String>,
    pub summary: String,
}

/// Prepared Telegram Bot API HTTP request with redacted endpoint preview (zero token leaks).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedTelegramRequest {
    pub redacted_endpoint_preview: String,
    pub payload_json: Value,
    pub approve_callback_data: String,
    pub reject_callback_data: String,
}

/// Verified human decision parsed from a Telegram inline-keyboard callback query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalDecision {
    Approved { job_id: String },
    Rejected { job_id: String },
}

/// Telegram Bot API delivery and approval adapter.
#[derive(Debug, Clone)]
pub struct TelegramApprovalAdapter {
    authorized_chat_id: i64,
}

impl TelegramApprovalAdapter {
    /// Creates a validated adapter bound to a single authorized creator `chat_id`.
    /// Validates `bot_token` format without retaining or logging the raw token in error messages.
    pub fn new(bot_token: &str, authorized_chat_id: i64) -> NotifyResult<Self> {
        validate_telegram_bot_token(bot_token)?;
        if authorized_chat_id == 0 {
            return Err(NotifyError::InvalidChatId);
        }
        Ok(Self { authorized_chat_id })
    }

    /// Returns the authorized creator chat ID.
    #[must_use]
    pub const fn authorized_chat_id(&self) -> i64 {
        self.authorized_chat_id
    }

    /// Builds a Telegram `sendMessage` preview card with Approve & Reject inline keyboard buttons.
    pub fn build_approval_preview(
        &self,
        preview: &ApprovalPreviewMessage,
    ) -> NotifyResult<PreparedTelegramRequest> {
        validate_job_id(&preview.job_id)?;
        if preview.title.trim().is_empty() || preview.summary.trim().is_empty() {
            return Err(NotifyError::EmptyNotificationContent);
        }

        let approve_data = format!("capstudio:approve:{}", preview.job_id);
        let reject_data = format!("capstudio:reject:{}", preview.job_id);
        debug_assert!(approve_data.len() <= TELEGRAM_MAX_CALLBACK_BYTES);
        debug_assert!(reject_data.len() <= TELEGRAM_MAX_CALLBACK_BYTES);

        let platforms = if preview.target_platforms.is_empty() {
            "Local Export".to_owned()
        } else {
            preview
                .target_platforms
                .iter()
                .map(|t| scrub_secrets(t))
                .collect::<Vec<_>>()
                .join(", ")
        };

        let scrubbed_summary = scrub_secrets(&preview.summary);
        let text = format!(
            "CapStudio Draft Ready for Approval\nTitle: {}\nDuration: {}s\nTargets: {}\nSummary: {}",
            scrub_secrets(&preview.title),
            preview.duration_sec,
            platforms,
            scrubbed_summary
        );

        let payload_json = json!({
            "chat_id": self.authorized_chat_id,
            "text": text,
            "disable_web_page_preview": true,
            "reply_markup": {
                "inline_keyboard": [
                    [
                        {
                            "text": "Approve & Publish",
                            "callback_data": approve_data,
                        },
                        {
                            "text": "Reject Draft",
                            "callback_data": reject_data,
                        }
                    ]
                ]
            }
        });

        Ok(PreparedTelegramRequest {
            redacted_endpoint_preview:
                "https://api.telegram.org/bot[REDACTED_BOT_TOKEN]/sendMessage".to_owned(),
            payload_json,
            approve_callback_data: approve_data,
            reject_callback_data: reject_data,
        })
    }

    /// Verifies an incoming Telegram `callback_query` against the authorized owner `chat_id`.
    pub fn verify_callback(
        &self,
        sender_chat_id: i64,
        callback_data: &str,
    ) -> NotifyResult<ApprovalDecision> {
        if sender_chat_id != self.authorized_chat_id {
            return Err(NotifyError::UnauthorizedApprover);
        }
        if callback_data.len() > TELEGRAM_MAX_CALLBACK_BYTES {
            return Err(NotifyError::InvalidCallbackPayload);
        }
        if let Some(job_id) = callback_data.strip_prefix("capstudio:approve:") {
            validate_job_id(job_id)?;
            Ok(ApprovalDecision::Approved {
                job_id: job_id.to_owned(),
            })
        } else if let Some(job_id) = callback_data.strip_prefix("capstudio:reject:") {
            validate_job_id(job_id)?;
            Ok(ApprovalDecision::Rejected {
                job_id: job_id.to_owned(),
            })
        } else {
            Err(NotifyError::InvalidCallbackPayload)
        }
    }
}

fn validate_telegram_bot_token(token: &str) -> NotifyResult<()> {
    let trimmed = token.trim();
    let Some((bot_id, secret)) = trimmed.split_once(':') else {
        return Err(NotifyError::InvalidBotToken);
    };
    if bot_id.is_empty()
        || !bot_id.bytes().all(|b| b.is_ascii_digit())
        || secret.len() < 16
        || !secret
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(NotifyError::InvalidBotToken);
    }
    Ok(())
}

pub(crate) fn validate_job_id(job_id: &str) -> NotifyResult<()> {
    if job_id.is_empty() || job_id.len() > MAX_APPROVAL_JOB_ID_LEN {
        return Err(NotifyError::InvalidJobId {
            reason: "job_id length must be 1..=44 bytes",
        });
    }
    if !job_id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(NotifyError::InvalidJobId {
            reason: "job_id must contain only ASCII alphanumeric, '-', or '_'",
        });
    }
    Ok(())
}

/// Scrubs accidental API keys or tokens from outbound notification text.
#[must_use]
fn is_windows_user_path(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    bytes.len() >= 9
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (lower[2..].starts_with("\\users\\") || lower[2..].starts_with("/users/"))
}

fn is_telegram_secret(tok: &str) -> bool {
    let trimmed = tok.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | '{' | '}' | '(' | ')' | '[' | ']'));
    let lower = trimmed.to_ascii_lowercase();
    let path_lower = lower
        .strip_prefix("file://localhost")
        .or_else(|| lower.strip_prefix("file://"))
        .unwrap_or(&lower);
    let path_lower = path_lower
        .strip_prefix('/')
        .filter(|rest| is_windows_user_path(rest))
        .unwrap_or(path_lower);
    trimmed.starts_with("sk-")
        || trimmed.starts_with("sk_live_")
        || trimmed.starts_with("rk_live_")
        || trimmed.starts_with("ghp_")
        || trimmed.starts_with("gho_")
        || trimmed.starts_with("ghs_")
        || trimmed.starts_with("github_pat_")
        || trimmed.starts_with("AIza")
        || trimmed.starts_with("ya29.")
        || trimmed.starts_with("eyJ")
        || trimmed.starts_with("gsk_")
        || trimmed.starts_with("xoxb-")
        || trimmed.starts_with("xoxp-")
        || trimmed.starts_with("AKIA")
        || trimmed.starts_with("ASIA")
        || trimmed.starts_with("glpat-")
        || trimmed.starts_with("hf_")
        || trimmed.starts_with("-----BEGIN")
        || path_lower.starts_with("/home/")
        || path_lower.starts_with("/users/")
        || is_windows_user_path(path_lower)
        || (trimmed.starts_with("bot") && trimmed.contains(':') && trimmed.len() > 20)
}

pub fn scrub_secrets(input: &str) -> String {
    let mut redact_next_bearer = false;
    input
        .split_whitespace()
        .map(|tok| {
            if redact_next_bearer {
                redact_next_bearer = false;
                return "[REDACTED]".to_owned();
            }
            let b_norm = tok.trim_matches(|c: char| matches!(c, '"' | '\'')).to_ascii_lowercase();
            if b_norm == "bearer" || b_norm.ends_with(":bearer") || b_norm.ends_with("=bearer") {
                redact_next_bearer = true;
                return tok.to_owned();
            }
            let mut working = tok.to_owned();
            let mut url_changed = false;
            if working.to_ascii_lowercase().contains("/bot") && working.contains(':') {
                let mut parts: Vec<String> = Vec::new();
                let mut bot_changed = false;
                for seg in working.split('/') {
                    let seg_low = seg.to_ascii_lowercase();
                    if seg_low.starts_with("bot") && seg.contains(':') && seg.len() > 20 {
                        parts.push("[REDACTED]".to_owned());
                        bot_changed = true;
                    } else {
                        parts.push(seg.to_owned());
                    }
                }
                if bot_changed {
                    working = parts.join("/");
                    url_changed = true;
                }
            }
            if let Some((scheme_user, host_rest)) = working.rsplit_once('@')
                && scheme_user.contains("://")
                && let Some((scheme_or_user, cred)) = scheme_user.rsplit_once(':')
                && !cred.is_empty()
            {
                working = format!("{scheme_or_user}:[REDACTED]@{host_rest}");
                url_changed = true;
            }
            if let Some(split_idx) = working.find(['?', '#']) {
                let (base, rest) = working.split_at(split_idx);
                let delim = &rest[..1];
                let q = &rest[1..];
                let mut q_changed = false;
                let safe_base = if is_telegram_secret(base) {
                    q_changed = true;
                    "[REDACTED]"
                } else {
                    base
                };
                let mut rebuilt_q = String::with_capacity(q.len());
                let mut rem = q;
                while !rem.is_empty() {
                    let (pair, sep, next) = match rem.find(['&', '#', ';']) {
                        Some(idx) => (&rem[..idx], &rem[idx..idx + 1], &rem[idx + 1..]),
                        None => (rem, "", ""),
                    };
                    if let Some((k, v)) = pair.split_once('=')
                        && is_telegram_secret(v)
                    {
                        q_changed = true;
                        rebuilt_q.push_str(k);
                        rebuilt_q.push_str("=[REDACTED]");
                    } else {
                        rebuilt_q.push_str(pair);
                    }
                    rebuilt_q.push_str(sep);
                    rem = next;
                }
                if q_changed {
                    working = format!("{safe_base}{delim}{rebuilt_q}");
                    url_changed = true;
                }
            }
            if url_changed {
                return working;
            }
            let low_tok = tok.to_ascii_lowercase();
            if low_tok.contains("discord.com/api/webhooks/") || low_tok.contains("discordapp.com/api/webhooks/") {
                "[REDACTED]".to_owned()
            } else if let Some((prefix, val)) = tok.rsplit_once('=')
                && is_telegram_secret(val)
            {
                format!("{prefix}=[REDACTED]")
            } else if let Some((prefix, val)) = tok.rsplit_once(':')
                && !prefix.is_empty()
                && !is_telegram_secret(tok)
                && is_telegram_secret(val)
            {
                format!("{prefix}:[REDACTED]")
            } else if is_telegram_secret(tok) {
                "[REDACTED]".to_owned()
            } else {
                tok.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
