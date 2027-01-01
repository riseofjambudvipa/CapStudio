// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_diagnostics::DiagnosticRedactor;

#[test]
fn diagnostics_redactor_scrubs_non_url_sensitive_key_values() {
    let redactor = DiagnosticRedactor::new();
    let clean = redactor.redact("frame_rate=60 status=ok");
    assert_eq!(clean.redacted_text, "frame_rate=60 status=ok");

    let leaked = redactor.redact("api_key=my_custom_secret_987 password=TopSecret! token:abc123def");
    assert!(!leaked.redacted_text.contains("my_custom_secret_987"));
    assert!(!leaked.redacted_text.contains("TopSecret!"));
    assert!(!leaked.redacted_text.contains("abc123def"));
}
