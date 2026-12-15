// SPDX-License-Identifier: Apache-2.0

//! User delivery & human-in-the-loop approval adapters: Telegram Bot API preview + Approve/Reject
//! flow, Discord Webhooks, and local desktop/mobile alerts with secret redaction.

pub mod channels;
pub mod error;
pub mod http_delivery;
pub mod telegram;

pub use channels::{
    AlertUrgency, DiscordWebhookAdapter, LocalAlertNotification, PreparedDiscordWebhook,
};
pub use error::{NotifyError, NotifyResult};
pub use http_delivery::{DeliveryReceipt, NotifyHttpClient};
pub use telegram::{
    ApprovalDecision, ApprovalPreviewMessage, MAX_APPROVAL_JOB_ID_LEN, PreparedTelegramRequest,
    TELEGRAM_MAX_CALLBACK_BYTES, TelegramApprovalAdapter, scrub_secrets,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_preview() -> ApprovalPreviewMessage {
        ApprovalPreviewMessage {
            job_id: "render_job_2026_01".to_owned(),
            title: "Rust 1.95 Video Engine".to_owned(),
            duration_sec: 45,
            target_platforms: vec!["YouTube Shorts".to_owned(), "Instagram Reels".to_owned()],
            summary: "Rendered cleanly without key sk-or-v1-secret999".to_owned(),
        }
    }

    #[test]
    fn telegram_adapter_builds_inline_keyboard_redacts_secrets_and_enforces_token_format() {
        let adapter = TelegramApprovalAdapter::new("123456789:ABCDEF_ghijklmnop12345", 987_654_321)
            .expect("valid telegram adapter");
        let req = adapter
            .build_approval_preview(&sample_preview())
            .expect("preview builds");

        assert!(req.redacted_endpoint_preview.contains("[REDACTED_BOT_TOKEN]"));
        assert!(!req.redacted_endpoint_preview.contains("ABCDEF_ghijklmnop12345"));
        assert!(req.approve_callback_data.len() <= TELEGRAM_MAX_CALLBACK_BYTES);
        assert!(req.reject_callback_data.len() <= TELEGRAM_MAX_CALLBACK_BYTES);

        let text = req.payload_json["text"].as_str().expect("text field");
        assert!(!text.contains("sk-or-v1-secret999"));
        assert!(text.contains("[REDACTED]"));

        // Negative: malformed bot token and oversized job ID must fail.
        assert!(matches!(
            TelegramApprovalAdapter::new("not-a-valid-token", 123),
            Err(NotifyError::InvalidBotToken)
        ));
        let mut long_job = sample_preview();
        long_job.job_id = "j".repeat(60);
        assert!(matches!(
            adapter.build_approval_preview(&long_job),
            Err(NotifyError::InvalidJobId { .. })
        ));
    }

    #[test]
    fn telegram_callback_verifier_authenticates_owner_chat_and_rejects_unauthorized_users() {
        let adapter = TelegramApprovalAdapter::new("123456789:ABCDEF_ghijklmnop12345", 555_111)
            .expect("valid adapter");

        assert_eq!(
            adapter
                .verify_callback(555_111, "capstudio:approve:render_job_2026_01")
                .expect("owner approve"),
            ApprovalDecision::Approved {
                job_id: "render_job_2026_01".to_owned()
            }
        );
        assert_eq!(
            adapter
                .verify_callback(555_111, "capstudio:reject:render_job_2026_01")
                .expect("owner reject"),
            ApprovalDecision::Rejected {
                job_id: "render_job_2026_01".to_owned()
            }
        );

        // Negative: different chat_id is strictly blocked.
        assert!(matches!(
            adapter.verify_callback(999_999, "capstudio:approve:render_job_2026_01"),
            Err(NotifyError::UnauthorizedApprover)
        ));

        // Negative: tampered callback prefix rejected.
        assert!(matches!(
            adapter.verify_callback(555_111, "other:approve:render_job_2026_01"),
            Err(NotifyError::InvalidCallbackPayload)
        ));
    }

    #[test]
    fn discord_webhook_blocks_ssrf_and_local_alert_scrubs_secrets() {
        let webhook = DiscordWebhookAdapter
            .build_embed(
                "https://discord.com/api/webhooks/123456789012345678/SecretWebhookToken_ABC123",
                &sample_preview(),
            )
            .expect("valid discord embed");
        assert_eq!(
            webhook.redacted_endpoint_preview,
            "https://discord.com/api/webhooks/[REDACTED]"
        );
        assert!(!webhook.redacted_endpoint_preview.contains("SecretWebhookToken"));

        // Negative: non-Discord / localhost SSRF URLs must be rejected.
        assert!(matches!(
            DiscordWebhookAdapter.build_embed("http://127.0.0.1:8080/hook", &sample_preview()),
            Err(NotifyError::UnsafeWebhookUrl)
        ));

        let alert = LocalAlertNotification::new(
            "render_job_2026_01",
            "Draft Ready",
            "Check draft with ghp_secret12345",
            AlertUrgency::ActionRequired,
        )
        .expect("local alert");
        assert!(!alert.body.contains("ghp_secret12345"));
        assert!(alert.body.contains("[REDACTED]"));
    }
}
