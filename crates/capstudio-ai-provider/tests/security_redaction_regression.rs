// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_provider::LocalSecretRedactor;
use capstudio_api::SecretRedactor;

#[test]
fn redactor_scrubs_stripe_github_and_file_uri_paths() {
    let redactor = LocalSecretRedactor;
    let input = "key:sk_live_51AbCdEfGhIjKlMnOp rk_live_999 gho_token123 ghs_app456 \
                 file:///home/alice/project.mp4 file:///C:/Users/alice/video.mp4 ok=42";
    let redacted = redactor.redact(input);

    assert!(!redacted.contains("sk_live_51AbCdEfGhIjKlMnOp"));
    assert!(!redacted.contains("rk_live_999"));
    assert!(!redacted.contains("gho_token123"));
    assert!(!redacted.contains("ghs_app456"));
    assert!(!redacted.contains("/home/alice"));
    assert!(!redacted.contains("Users/alice"));
    assert!(redacted.contains("ok=42"));
}
