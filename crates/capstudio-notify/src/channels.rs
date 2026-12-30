// SPDX-License-Identifier: Apache-2.0

//! Discord Webhook adapter and cross-platform local desktop/mobile alert builder.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{NotifyError, NotifyResult};
use crate::telegram::{ApprovalPreviewMessage, scrub_secrets, validate_job_id};

/// Prepared Discord Webhook payload with redacted endpoint URL (zero webhook token leakage).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedDiscordWebhook {
    pub redacted_endpoint_preview: String,
    pub payload_json: Value,
}

/// Discord Webhook delivery adapter enforcing strict HTTPS official Discord host validation.
#[derive(Debug, Default, Clone, Copy)]
pub struct DiscordWebhookAdapter;

impl DiscordWebhookAdapter {
    /// Validates the webhook URL and builds a secret-redacted Discord embed payload.
    pub fn build_embed(
        &self,
        webhook_url: &str,
        preview: &ApprovalPreviewMessage,
    ) -> NotifyResult<PreparedDiscordWebhook> {
        validate_discord_webhook_url(webhook_url)?;
        validate_job_id(&preview.job_id)?;
        if preview.title.trim().is_empty() || preview.summary.trim().is_empty() {
            return Err(NotifyError::EmptyNotificationContent);
        }

        let payload_json = json!({
            "username": "CapStudio Autopilot",
            "embeds": [
                {
                    "title": scrub_secrets(&preview.title),
                    "description": scrub_secrets(&preview.summary),
                    "color": 0x005B_8DEF_u32,
                    "fields": [
                        { "name": "Job ID", "value": preview.job_id, "inline": true },
                        { "name": "Duration", "value": format!("{}s", preview.duration_sec), "inline": true },
                        { "name": "Targets", "value": preview.target_platforms.iter().map(|t| scrub_secrets(t)).collect::<Vec<_>>().join(", "), "inline": false }
                    ]
                }
            ]
        });

        Ok(PreparedDiscordWebhook {
            redacted_endpoint_preview: "https://discord.com/api/webhooks/[REDACTED]".to_owned(),
            payload_json,
        })
    }
}

fn validate_discord_webhook_url(url: &str) -> NotifyResult<()> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://discord.com/api/webhooks/")
        .or_else(|| lower.strip_prefix("https://discordapp.com/api/webhooks/"))
        .ok_or(NotifyError::UnsafeWebhookUrl)?;

    let mut parts = rest.split('/');
    let channel_id = parts.next().unwrap_or_default();
    let token = parts.next().unwrap_or_default();
    if channel_id.is_empty()
        || !channel_id.bytes().all(|b| b.is_ascii_digit())
        || token.len() < 16
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        || parts.next().is_some()
    {
        return Err(NotifyError::UnsafeWebhookUrl);
    }
    Ok(())
}

/// Urgency level for local OS desktop/mobile notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertUrgency {
    Info,
    ActionRequired,
    Failure,
}

/// Cross-platform local desktop/mobile alert (Windows/macOS/Linux/Android/iOS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalAlertNotification {
    pub job_id: String,
    pub title: String,
    pub body: String,
    pub urgency: AlertUrgency,
}

impl LocalAlertNotification {
    /// Builds a validated, secret-scrubbed local OS notification.
    pub fn new(
        job_id: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
        urgency: AlertUrgency,
    ) -> NotifyResult<Self> {
        let job_id = job_id.into();
        let title = title.into();
        let body = body.into();
        validate_job_id(&job_id)?;
        if title.trim().is_empty() || body.trim().is_empty() {
            return Err(NotifyError::EmptyNotificationContent);
        }
        Ok(Self {
            job_id,
            title: scrub_secrets(&title),
            body: scrub_secrets(&body),
            urgency,
        })
    }
}
