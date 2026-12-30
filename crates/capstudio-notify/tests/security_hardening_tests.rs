// SPDX-License-Identifier: Apache-2.0

use capstudio_notify::channels::DiscordWebhookAdapter;
use capstudio_notify::telegram::{ApprovalPreviewMessage, TelegramApprovalAdapter, scrub_secrets};

#[test]
fn telegram_scrubber_redacts_embedded_bot_urls_and_query_params() {
    let bot_url = "https://api.telegram.org/bot123456789:AAH_very_secret_bot_token_12345/sendMessage";
    let out_bot = scrub_secrets(bot_url);
    assert!(!out_bot.contains("AAH_very_secret_bot_token_12345"));
    assert!(out_bot.contains("/[REDACTED]/sendMessage"));

    let query_url = "https://example.com/hook?a=1&key=sk-live123456789&b=2";
    let out_q = scrub_secrets(query_url);
    assert!(!out_q.contains("sk-live123456789"));
    assert!(out_q.contains("key=[REDACTED]"));
}

#[test]
fn notifiers_scrub_target_platforms_field() {
    let preview = ApprovalPreviewMessage {
        job_id: "job_42".into(),
        title: "Render ready".into(),
        summary: "Clip exported cleanly".into(),
        duration_sec: 30,
        target_platforms: vec!["YouTube".into(), "webhook=sk-secret123456".into()],
    };
    let tg = TelegramApprovalAdapter::new("123456789:AAH_test_token_1234567890", 1001).expect("notifier");
    let tg_msg = tg.build_approval_preview(&preview).expect("tg preview");
    assert!(!tg_msg.payload_json.to_string().contains("sk-secret123456"));

    let dc = DiscordWebhookAdapter;
    let dc_msg = dc
        .build_embed(
            "https://discord.com/api/webhooks/123456789012345678/abcdefghijklmnop1234",
            &preview,
        )
        .expect("dc preview");
    assert!(!dc_msg.payload_json.to_string().contains("sk-secret123456"));
}
