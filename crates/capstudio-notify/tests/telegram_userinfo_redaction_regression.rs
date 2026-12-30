// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_notify::scrub_secrets;

#[test]
fn telegram_scrubber_redacts_colon_bearer_and_url_userinfo_and_preserves_clean_text() {
    let scrubbed = scrub_secrets("Authorization:Bearer opaque_tok_999 https://bob:my_pw@proxy.example.com/hook");
    assert!(!scrubbed.contains("opaque_tok_999"));
    assert!(!scrubbed.contains("my_pw"));
    assert!(scrubbed.contains("[REDACTED]"));

    assert_eq!(scrub_secrets("export finished cleanly"), "export finished cleanly");
}
