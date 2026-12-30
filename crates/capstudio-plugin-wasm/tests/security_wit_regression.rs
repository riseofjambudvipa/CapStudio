// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_plugin_wasm::audit_zero_ambient_authority;

#[test]
fn plugin_wasm_allowlist_blocks_wasi_variants_and_allows_capstudio() {
    let bad = audit_zero_ambient_authority(&[
        " wasi:filesystem/types",
        "wasi:cli/stdin",
        "wasi_snapshot_preview1",
    ]);
    assert!(!bad.allowed);
    assert_eq!(bad.forbidden_imports.len(), 3);

    let ok = audit_zero_ambient_authority(&["capstudio:effect/process", "capstudio::log_metric"]);
    assert!(ok.allowed);
}
