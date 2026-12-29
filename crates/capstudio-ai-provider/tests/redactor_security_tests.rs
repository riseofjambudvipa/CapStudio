// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_provider::LocalSecretRedactor;
use capstudio_api::SecretRedactor;

#[test]
fn local_secret_redactor_scrubs_bearer_aws_gitlab_hf_and_colon_tokens() {
    let r = LocalSecretRedactor;
    assert_eq!(r.redact("hello world"), "hello world");

    let out = r.redact(
        "Authorization: Bearer opaque-secret-999 AKIAIOSFODNN7EXAMPLE glpat-abc123 hf_xyz789 key:sk-live-secret123",
    );
    assert!(!out.contains("opaque-secret-999"), "bearer leaked: {out}");
    assert!(!out.contains("AKIAIOSFODNN7EXAMPLE"), "aws leaked: {out}");
    assert!(!out.contains("glpat-abc123"), "gitlab leaked: {out}");
    assert!(!out.contains("hf_xyz789"), "hf leaked: {out}");
    assert!(!out.contains("sk-live-secret123"), "colon secret leaked: {out}");
}
