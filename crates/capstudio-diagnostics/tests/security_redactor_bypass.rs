// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for diagnostic secret redaction edge cases.

use capstudio_diagnostics::DiagnosticRedactor;

#[test]
fn redactor_preserves_safe_text_and_scrubs_delimiter_and_bearer_variants() {
    let redactor = DiagnosticRedactor::default();

    // Positive: benign diagnostic line stays intact.
    let safe = redactor.redact("Render pipeline initialized at 60fps on vulkan");
    assert_eq!(safe.redaction_count, 0);
    assert_eq!(safe.redacted_text, "Render pipeline initialized at 60fps on vulkan");

    // Negative: =Bearer, angle-bracketed key, and multi-delimiter k=v secret.
    let leaky = "auth=Bearer secretTok999 <sk-proj-1234567890abcdef> url=https://ex.test/?a=1&api_key=myTopSecret";
    let res = redactor.redact(leaky);
    assert!(res.redaction_count >= 3);
    assert!(!res.redacted_text.contains("secretTok999"));
    assert!(!res.redacted_text.contains("sk-proj-1234567890abcdef"));
    assert!(!res.redacted_text.contains("myTopSecret"));
}
