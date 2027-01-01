// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_notify::telegram::scrub_secrets;

#[test]
fn telegram_scrubber_redacts_fragment_and_semicolon_params() {
    let safe = scrub_secrets("https://example.com/ok?page=2");
    assert_eq!(safe, "https://example.com/ok?page=2");

    let out = scrub_secrets(
        "https://example.com/cb#token=sk-or-v1-fragsecret123 https://example.com/cb?a=1;key=sk-or-v1-semisecret456",
    );
    assert!(!out.contains("sk-or-v1-fragsecret123"), "fragment secret leaked: {out}");
    assert!(!out.contains("sk-or-v1-semisecret456"), "semicolon secret leaked: {out}");
}
