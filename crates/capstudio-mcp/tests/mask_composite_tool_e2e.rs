// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for the 27th MCP tool
//! `vfx.prompt_mask_composite`.

use capstudio_mcp::{
    capstudio_mcp_tools, execute_mask_composite_tool, parse_mask_composite_request,
    validate_mask_composite_mcp_firewall,
};
use serde_json::json;

#[test]
fn registry_contains_27th_tool_prompt_mask_composite() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 29, "expected 29 CapStudio MCP tools");
    assert!(
        tools.iter().any(|t| t.name == "vfx.prompt_mask_composite"),
        "vfx.prompt_mask_composite must be registered"
    );
}

#[test]
fn positive_behind_subject_composite_plan_patch_and_zero_lsb_bypass() {
    let req = parse_mask_composite_request(&json!({
        "clip_id": "clip_hero_01",
        "model_id": "sam2.1-hiera-tiny-int8",
        "license": "Apache-2.0",
        "bg_desaturate": 0.6,
        "bg_gain": 0.8,
        "subject_gain": 1.1,
        "caption_opacity": 0.95,
        "feather_radius": 2,
        "emit_patch": true
    }))
    .expect("valid composite request");

    let out = execute_mask_composite_tool(&req).expect("composite tool succeeds");
    assert_eq!(out["ram_within_mobile_cap"], true);
    assert_eq!(out["is_zero_lsb_bypass"], false);
    assert!(out["dry_run_patch"].is_array());

    let bypass_req = parse_mask_composite_request(&json!({
        "clip_id": "clip_hero_01",
        "bypass": true
    }))
    .expect("valid bypass request");
    let bypass_out = execute_mask_composite_tool(&bypass_req).expect("bypass succeeds");
    assert_eq!(bypass_out["is_zero_lsb_bypass"], true);
}

#[test]
fn negative_firewall_pointer_injection_and_ram_overflow_fail_closed() {
    for (m, l, ram) in [
        ("edgesam-int8", "Apache-2.0", 96),
        ("sam2.1-hiera-tiny-int8", "GPL-3.0", 96),
        ("sam2.1-hiera-tiny-int8", "CC-BY-NC-4.0", 96),
        ("unlisted-seg", "Apache-2.0", 96),
        ("sam2.1-hiera-tiny\u{200B}", "Apache-2.0", 96),
        ("sam2.1-hiera-tiny-int8", "Apache-2.0", 256),
    ] {
        assert!(validate_mask_composite_mcp_firewall(m, l, ram).is_err());
    }
    assert!(parse_mask_composite_request(&json!({"clip_id": "../escape"})).is_err());
    assert!(parse_mask_composite_request(&json!({"clip_id": "a~0b"})).is_err());
    assert!(parse_mask_composite_request(&json!({"clip_id": "ok", "feather_radius": 9})).is_err());
}
