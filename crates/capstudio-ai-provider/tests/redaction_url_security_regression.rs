// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_ai_provider::LocalSecretRedactor;
use capstudio_api::SecretRedactor;

#[test]
fn provider_redactor_handles_at_in_passwords_and_multi_delimiters() {
    let redactor = LocalSecretRedactor;
    let out = redactor.redact(
        "https://user:p@ssword@example.com/v1 error:key:sk-or-v1-secret123456 env=KEY=sk-or-v1-other987654",
    );
    assert!(!out.contains("ssword"), "password after @ leaked: {out}");
    assert!(!out.contains("sk-or-v1-secret123456"), "colon-prefixed key leaked: {out}");
    assert!(!out.contains("sk-or-v1-other987654"), "equals-prefixed key leaked: {out}");

    let benign = redactor.redact("Render timeline clip 01 at 24fps");
    assert_eq!(benign, "Render timeline clip 01 at 24fps");
}
