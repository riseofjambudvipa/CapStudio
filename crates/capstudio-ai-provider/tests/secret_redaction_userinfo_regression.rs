// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_ai_provider::LocalSecretRedactor;
use capstudio_api::ai::SecretRedactor;

#[test]
fn redactor_scrubs_colon_bearer_and_url_userinfo_without_mangling_benign_text() {
    let r = LocalSecretRedactor;
    let out = r.redact("Authorization:Bearer opaque_tok_123 https://alice:supersecret@api.example.com/v1");
    assert!(!out.contains("opaque_tok_123"));
    assert!(!out.contains("supersecret"));
    assert!(out.contains("[REDACTED]"));

    let clean = r.redact("render completed at 60fps");
    assert_eq!(clean, "render completed at 60fps");
}
