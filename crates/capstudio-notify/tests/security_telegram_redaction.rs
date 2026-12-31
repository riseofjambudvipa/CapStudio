// SPDX-License-Identifier: Apache-2.0

use capstudio_notify::telegram::scrub_secrets;

#[test]
fn telegram_redactor_scrubs_sensitive_url_base_with_query_secret() {
    let input = "file:///home/alice/clip.mp4?token=bot123456789:AAH_secret_token_value_12345&key=sk-or-v1-secret999";
    let out = scrub_secrets(input);
    assert!(!out.contains("alice"));
    assert!(!out.contains("AAH_secret"));
    assert!(!out.contains("sk-or-v1"));

    let safe = scrub_secrets("Render finished cleanly");
    assert_eq!(safe, "Render finished cleanly");
}
