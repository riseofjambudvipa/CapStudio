// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_provider::LocalSecretRedactor;
use capstudio_api::SecretRedactor;

#[test]
fn provider_redactor_scrubs_sensitive_url_base_with_query_secret() {
    let redactor = LocalSecretRedactor;
    let out = redactor.redact("file:///home/alice/clip.mp4?token=sk-or-v1-secret999");
    assert!(!out.contains("alice"));
    assert!(!out.contains("sk-or-v1"));

    let safe = redactor.redact("https://api.example.com/v1/models?page=2");
    assert_eq!(safe, "https://api.example.com/v1/models?page=2");
}
