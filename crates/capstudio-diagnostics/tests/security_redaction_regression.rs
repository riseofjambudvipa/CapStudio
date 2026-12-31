// SPDX-License-Identifier: Apache-2.0

use capstudio_diagnostics::DiagnosticRedactor;

#[test]
fn redactor_scrubs_home_path_with_query_secret_header_bearer_and_userinfo() {
    let redactor = DiagnosticRedactor::new();

    let url_home = redactor.redact("file:///home/alice/project.mp4?token=sk-or-v1-secret999");
    assert!(!url_home.redacted_text.contains("alice"));
    assert!(!url_home.redacted_text.contains("sk-or-v1"));

    let hdr = redactor.redact("Authorization:Bearer opaque_token_xyz_99");
    assert!(!hdr.redacted_text.contains("opaque_token_xyz_99"));

    let userinfo = redactor.redact("https://alice:supersecret@api.example.com/v1/export");
    assert!(!userinfo.redacted_text.contains("supersecret"));
    assert!(userinfo.redacted_text.contains("api.example.com"));

    let clean = redactor.redact("Export completed in 420ms at 1080p");
    assert_eq!(clean.redaction_count, 0);
    assert_eq!(clean.redacted_text, "Export completed in 420ms at 1080p");
}
