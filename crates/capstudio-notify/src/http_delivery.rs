// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Live `rustls`-backed HTTP/HTTPS delivery transport for Telegram Bot API approval
//! previews and Discord Webhooks with SSRF guards and zero token leakage.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use ureq::Agent;
use ureq::config::Config;

use crate::channels::DiscordWebhookAdapter;
use crate::error::{NotifyError, NotifyResult};
use crate::telegram::{ApprovalPreviewMessage, TelegramApprovalAdapter, scrub_secrets};

/// Verified delivery receipt returned after sending a live notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryReceipt {
    /// Channel identifier (`"telegram"` or `"discord"`).
    pub channel: String,
    /// HTTP status code returned by the remote endpoint.
    pub status_code: u16,
    /// Redacted endpoint preview (never contains raw bot tokens or webhook secrets).
    pub redacted_endpoint: String,
    /// Approval job identifier associated with this delivery.
    pub job_id: String,
}

/// Real `ureq` (`rustls`) HTTP/HTTPS client for CapStudio creator notifications.
#[derive(Debug, Clone)]
pub struct NotifyHttpClient {
    agent: Agent,
}

impl Default for NotifyHttpClient {
    fn default() -> Self {
        Self::with_timeout(Duration::from_secs(15))
    }
}

impl NotifyHttpClient {
    /// Creates a `NotifyHttpClient` backed by `rustls` with redirects disabled.
    #[must_use]
    pub fn with_timeout(timeout: Duration) -> Self {
        let config = Config::builder()
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        Self {
            agent: Agent::new_with_config(config),
        }
    }

    /// Sends a Telegram approval preview with Approve/Reject inline buttons over HTTPS (`rustls`).
    pub fn send_telegram_preview(
        &self,
        adapter: &TelegramApprovalAdapter,
        bot_token: &str,
        preview: &ApprovalPreviewMessage,
    ) -> NotifyResult<DeliveryReceipt> {
        self.send_telegram_preview_with_base(
            adapter,
            "https://api.telegram.org",
            bot_token,
            preview,
            false,
        )
    }

    /// Sends a Telegram approval preview to a custom base URL (HTTPS required unless `allow_loopback` is true).
    pub fn send_telegram_preview_with_base(
        &self,
        adapter: &TelegramApprovalAdapter,
        api_base_url: &str,
        bot_token: &str,
        preview: &ApprovalPreviewMessage,
        allow_loopback: bool,
    ) -> NotifyResult<DeliveryReceipt> {
        let prepared = adapter.build_approval_preview(preview)?;
        let base = api_base_url.trim().trim_end_matches('/');
        if !is_allowed_telegram_base(base, allow_loopback) {
            return Err(NotifyError::UnsafeWebhookUrl);
        }
        let token = bot_token.trim();
        if !is_valid_telegram_bot_token(token) {
            return Err(NotifyError::InvalidBotToken);
        }

        let live_url = format!("{base}/bot{token}/sendMessage");
        let response = self
            .agent
            .post(&live_url)
            .header("Content-Type", "application/json")
            .header("User-Agent", "CapStudio-Notify/0.1")
            .send_json(&prepared.payload_json)
            .map_err(|e| NotifyError::HttpTransport {
                detail: scrub_token(&scrub_secrets(&e.to_string()), token),
            })?;

        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(NotifyError::HttpTransport {
                detail: format!("Telegram API returned HTTP {status}"),
            });
        }

        Ok(DeliveryReceipt {
            channel: "telegram".to_string(),
            status_code: status,
            redacted_endpoint: prepared.redacted_endpoint_preview,
            job_id: preview.job_id.clone(),
        })
    }

    /// Sends a Discord webhook embed over HTTPS (`rustls`) after strict SSRF validation.
    pub fn send_discord_webhook(
        &self,
        webhook_url: &str,
        preview: &ApprovalPreviewMessage,
    ) -> NotifyResult<DeliveryReceipt> {
        let prepared = DiscordWebhookAdapter.build_embed(webhook_url, preview)?;
        let response = self
            .agent
            .post(webhook_url.trim())
            .header("Content-Type", "application/json")
            .header("User-Agent", "CapStudio-Notify/0.1")
            .send_json(&prepared.payload_json)
            .map_err(|e| {
                let scrubbed = scrub_discord_webhook_error(&e.to_string(), webhook_url.trim());
                NotifyError::HttpTransport { detail: scrubbed }
            })?;

        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(NotifyError::HttpTransport {
                detail: format!("Discord webhook returned HTTP {status}"),
            });
        }

        Ok(DeliveryReceipt {
            channel: "discord".to_string(),
            status_code: status,
            redacted_endpoint: prepared.redacted_endpoint_preview,
            job_id: preview.job_id.clone(),
        })
    }
}

fn is_allowed_telegram_base(base: &str, allow_loopback: bool) -> bool {
    let lower = base.to_ascii_lowercase();
    if lower == "https://api.telegram.org" {
        return true;
    }
    if !allow_loopback {
        return false;
    }
    let Some(authority) = lower.strip_prefix("http://") else {
        return false;
    };
    if authority.is_empty()
        || authority.contains(['/', '?', '#', '@', '\\'])
        || authority.bytes().any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        return false;
    }
    let (host, port_opt) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };
    if host != "127.0.0.1" && host != "localhost" {
        return false;
    }
    match port_opt {
        Some(port_str) => !port_str.is_empty() && port_str.parse::<u16>().is_ok(),
        None => true,
    }
}

fn is_valid_telegram_bot_token(token: &str) -> bool {
    let Some((bot_id, secret)) = token.split_once(':') else {
        return false;
    };
    !bot_id.is_empty()
        && bot_id.bytes().all(|b| b.is_ascii_digit())
        && !secret.is_empty()
        && secret
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn scrub_discord_webhook_error(raw_error: &str, webhook_url: &str) -> String {
    let mut scrubbed = scrub_token(&scrub_secrets(raw_error), webhook_url);
    let path_only = webhook_url.split(['?', '#']).next().unwrap_or(webhook_url);
    if let Some(token_seg) = path_only.rsplit('/').find(|seg| !seg.is_empty())
        && token_seg.len() >= 16
    {
        scrubbed = scrub_token(&scrubbed, token_seg);
    }
    scrubbed
}

fn scrub_token(text: &str, secret: &str) -> String {
    if secret.is_empty() {
        text.to_string()
    } else {
        text.replace(secret, "[REDACTED]")
    }
}

#[cfg(test)]
mod security_tests {
    use super::*;

    #[test]
    fn telegram_base_blocks_ssrf_prefix_and_userinfo_bypasses() {
        assert!(is_allowed_telegram_base("https://api.telegram.org", false));
        assert!(is_allowed_telegram_base("http://127.0.0.1:8080", true));
        assert!(is_allowed_telegram_base("http://localhost:9000", true));
        assert!(!is_allowed_telegram_base("http://127.0.0.1:8080", false));
        assert!(!is_allowed_telegram_base("http://localhost.attacker.com", true));
        assert!(!is_allowed_telegram_base("http://127.0.0.1.evil.com:8080", true));
        assert!(!is_allowed_telegram_base("http://127.0.0.1@169.254.169.254", true));
        assert!(!is_allowed_telegram_base("http://localhost/path", true));
    }

    #[test]
    fn telegram_bot_token_blocks_url_injection() {
        assert!(is_valid_telegram_bot_token("123456789:AAH_abc-123XYZ"));
        assert!(!is_valid_telegram_bot_token("123:abc@evil.com#"));
        assert!(!is_valid_telegram_bot_token("123:abc/../../other"));
        assert!(!is_valid_telegram_bot_token("123:abc?x=1"));
        assert!(!is_valid_telegram_bot_token("abc:123456"));
    }
}
