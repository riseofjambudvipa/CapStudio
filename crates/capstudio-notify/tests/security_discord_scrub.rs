// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for Discord webhook scrubbing in notification redactor.

use capstudio_notify::telegram::scrub_secrets;

#[test]
fn notify_redactor_preserves_normal_text_and_scrubs_discord_webhooks() {
    // Positive: normal status text preserved.
    let ok = scrub_secrets("Export job #42 finished in 1.8s");
    assert_eq!(ok, "Export job #42 finished in 1.8s");

    // Negative: Discord webhook URL with secret token scrubbed.
    let leaked = "failed posting to https://discord.com/api/webhooks/1234567890/AbCdEfGhIjKlMnOpQrStUvWxYz";
    let scrubbed = scrub_secrets(leaked);
    assert!(!scrubbed.contains("AbCdEfGhIjKlMnOpQrStUvWxYz"));
    assert!(scrubbed.contains("[REDACTED]"));
}
