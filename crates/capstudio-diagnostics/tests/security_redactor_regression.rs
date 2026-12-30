// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_diagnostics::DiagnosticRedactor;

#[test]
fn diagnostics_redactor_scrubs_colon_pairs_file_uris_and_cloud_keys() {
    let redactor = DiagnosticRedactor::new();
    let sample = "token:sk-or-v1-secret123 file:///home/alice/clip.mp4 key=AKIAIOSFODNN7EXAMPLE";
    let res = redactor.redact(sample);
    assert!(!res.redacted_text.contains("sk-or-v1-secret123"));
    assert!(!res.redacted_text.contains("/home/alice"));
    assert!(!res.redacted_text.contains("AKIAIOSFODNN7EXAMPLE"));
    assert!(res.redaction_count >= 3);

    let clean = redactor.redact("render completed in 12ms at 60fps");
    assert_eq!(clean.redaction_count, 0);
}
