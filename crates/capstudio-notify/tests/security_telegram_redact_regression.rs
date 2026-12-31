// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_notify::scrub_secrets;

#[test]
fn telegram_scrub_secrets_redacts_both_userinfo_and_query_params() {
    let raw = "failed https://alice:supersecret@api.example.com/hook?key=sk-live-1234567890abcdef&ok=1";
    let cleaned = scrub_secrets(raw);
    assert!(!cleaned.contains("supersecret"), "userinfo secret leaked: {cleaned}");
    assert!(!cleaned.contains("sk-live-1234567890abcdef"), "query secret leaked: {cleaned}");
    assert!(cleaned.contains("ok=1"), "benign query param should remain: {cleaned}");

    // Positive: benign status message remains unchanged.
    let benign = "Export finished in 1.2s (1080p60)";
    assert_eq!(scrub_secrets(benign), benign);
}
