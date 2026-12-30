// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_mcp::validate_neural_stem_firewall;

#[test]
fn neural_stem_firewall_blocks_copyleft_model_suffixes_with_forged_mit_license() {
    assert!(validate_neural_stem_firewall("htdemucs-gpl", "MIT").is_err());
    assert!(validate_neural_stem_firewall("demucs-v4-cc-by-nc", "MIT").is_err());
    assert!(validate_neural_stem_firewall("htdemucs-research-only", "MIT").is_err());
    assert_eq!(validate_neural_stem_firewall("htdemucs", "MIT"), Ok("MIT"));
}
