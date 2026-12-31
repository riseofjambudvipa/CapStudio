// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Positive and negative security regression tests for `capstudio-mcp`
//! dry-run patch amplification caps, positive model-family allowlists,
//! JSON-Pointer sanitization, and localhost HTTP request handling.

use capstudio_mcp::dry_run::{
    MAX_DRY_RUN_PATCH_OPS, plan_dry_run_patch, plan_dry_run_patch_json,
};
use capstudio_mcp::neural_stem_six_tool::{
    parse_neural_stem_six_request, validate_neural_stem_six_firewall,
};
use capstudio_mcp::semantic_broll_tool::{
    parse_semantic_broll_request, validate_semantic_broll_firewall,
};
use serde_json::json;

#[test]
fn positive_dry_run_patch_applies_valid_edit() {
    let state = json!({"timeline": {"fps": 24, "tracks": []}});
    let patch_json = r#"[{"op":"replace","path":"/timeline/fps","value":60}]"#;
    let preview = plan_dry_run_patch_json(&state, patch_json).expect("valid patch should succeed");
    assert!(preview.has_changes);
    assert_eq!(preview.after["timeline"]["fps"], json!(60));
}

#[test]
fn negative_dry_run_patch_blocks_copy_amplification_dos() {
    let payload = "A".repeat(64 * 1024);
    let state = json!({"seed": payload});
    // Chain 10 copy operations that double state size each step (~64 MiB uncompressed).
    let mut ops = Vec::new();
    for i in 0..10 {
        ops.push(json!({"op": "copy", "from": "", "path": format!("/dup_{i}")}));
    }
    let patch: json_patch::Patch =
        serde_json::from_value(json!(ops)).expect("patch array should deserialize");
    let err = plan_dry_run_patch(&state, &patch)
        .expect_err("exponential copy amplification must fail closed");
    assert!(err.to_string().contains("safety cap"));
}

#[test]
fn negative_dry_run_patch_rejects_excessive_operation_count() {
    let state = json!({"k": 0});
    let ops: Vec<_> = (0..=MAX_DRY_RUN_PATCH_OPS)
        .map(|i| json!({"op": "replace", "path": "/k", "value": i}))
        .collect();
    let patch: json_patch::Patch =
        serde_json::from_value(json!(ops)).expect("patch array should deserialize");
    let err = plan_dry_run_patch(&state, &patch).expect_err("too many ops must fail closed");
    assert!(err.to_string().contains("exceeds maximum"));
}

#[test]
fn positive_and_negative_six_stem_firewall_and_clip_id_sanitization() {
    assert!(validate_neural_stem_six_firewall("htdemucs-6s-int8", "MIT").is_ok());

    // Unlisted model claiming MIT must be rejected by positive family allowlist.
    let err = validate_neural_stem_six_firewall("unknown-restricted-separator-v2", "MIT")
        .expect_err("unlisted model family must be rejected");
    assert!(err.contains("unapproved 6-stem model family"));

    // JSON-Pointer injection characters in clip_id must be rejected.
    let bad_clip = json!({"clip_id": "../tracks/0~1"});
    let clip_err = parse_neural_stem_six_request(&bad_clip)
        .expect_err("clip_id containing '/' or '~' must be rejected");
    assert!(clip_err.contains("without '/', '~'"));

    let ok_req = parse_neural_stem_six_request(&json!({"clip_id": "clip_vocal_01"}))
        .expect("clean clip_id and default HTDemucs-6s model should pass");
    assert_eq!(ok_req.clip_id, "clip_vocal_01");
}

#[test]
fn positive_and_negative_semantic_broll_model_family_allowlist() {
    assert!(
        validate_semantic_broll_firewall("google/siglip2-base-patch16-224", "Apache-2.0").is_ok()
    );

    // Unlisted vision model claiming Apache-2.0 must be blocked.
    let err = validate_semantic_broll_firewall("acme/proprietary-clip-xl", "Apache-2.0")
        .expect_err("unlisted vision model family must be rejected");
    assert!(err.contains("unapproved IntelliSearch B-roll model family"));

    let req = parse_semantic_broll_request(&json!({"track_id": "v2_broll"}))
        .expect("default SigLIP 2 request should pass");
    assert_eq!(req.track_id, "v2_broll");
}
