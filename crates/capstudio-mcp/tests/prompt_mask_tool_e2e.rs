// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for the 23rd localhost MCP tool
//! `vfx.prompt_mask_track`.

use capstudio_mcp::{
    capstudio_mcp_tools, execute_prompt_mask_track, parse_prompt_mask_request,
    prompt_mask_tool_descriptor, validate_prompt_mask_mcp_firewall,
};
use serde_json::json;

#[test]
fn prompt_mask_tool_is_registered_as_23rd_mcp_tool() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 28);
    assert!(tools.iter().any(|t| t.name == "vfx.prompt_mask_track"));
    let desc = prompt_mask_tool_descriptor();
    assert_eq!(desc.name, "vfx.prompt_mask_track");
}

#[test]
fn prompt_mask_tool_plans_sam21_track_and_emits_rfc6902_patch() {
    let args = json!({
        "clip_id": "clip_subject_01",
        "model_id": "sam2.1-hiera-tiny-int8",
        "license": "Apache-2.0",
        "width": 1280,
        "height": 720,
        "frame_count": 24,
        "point_x_norm": 0.48,
        "point_y_norm": 0.42,
        "positive_prompt": true,
        "occlusion_reinvoke_ratio": 0.15,
        "guided_radius": 4,
        "scene_cut_reset": true,
        "bypass": false,
        "emit_patch": true
    });
    let req = parse_prompt_mask_request(&args).expect("valid SAM 2.1 request");
    let out = execute_prompt_mask_track(&req);
    assert_eq!(out["status"], "ok");
    assert_eq!(out["frame_count"], 24);
    assert_eq!(out["decoder_invocations"], 2);
    assert_eq!(out["propagated_frames"], 22);
    assert_eq!(out["scene_cut_resets"], 1);
    assert_eq!(out["zero_lsb_bypass"], false);
    assert_eq!(out["ram_within_128mib"], true);
    assert_eq!(out["alpha_cache_sha256"].as_str().map(str::len), Some(64));
    assert_eq!(out["dry_run_patch"]["ops"], 1);
}

#[test]
fn prompt_mask_tool_supports_zero_lsb_bypass() {
    let args = json!({
        "clip_id": "clip_bypass",
        "model_id": "sam2.1-hiera-tiny-int8",
        "license": "Apache-2.0",
        "frame_count": 8,
        "bypass": true,
        "emit_patch": false
    });
    let req = parse_prompt_mask_request(&args).expect("valid bypass request");
    let out = execute_prompt_mask_track(&req);
    assert_eq!(out["status"], "ok");
    assert_eq!(out["zero_lsb_bypass"], true);
    assert_eq!(out["decoder_invocations"], 0);
    assert!(out["dry_run_patch"].is_null());
}

#[test]
fn prompt_mask_tool_blocks_edgesam_noncommercial_homoglyphs_and_ram_overflow() {
    assert!(validate_prompt_mask_mcp_firewall("EdgeSAM-Tiny", "Apache-2.0").is_err());
    assert!(validate_prompt_mask_mcp_firewall("edge_sam_v1", "MIT").is_err());
    assert!(validate_prompt_mask_mcp_firewall("sam2.1-hiera-tiny", "S-Lab-1.0").is_err());
    assert!(validate_prompt_mask_mcp_firewall("sam2.1-hiera-tiny", "CC-BY-NC-4.0").is_err());
    assert!(validate_prompt_mask_mcp_firewall("sam2.1-hiera-tiny", "GPL-3.0").is_err());
    // Non-ASCII Cyrillic homoglyph must be rejected fail-closed.
    assert!(validate_prompt_mask_mcp_firewall("s\u{0430}m2.1-hiera-tiny", "Apache-2.0").is_err());

    // RAM overflow (> 128 MiB: 2048*2048*40 = 160 MiB) must be rejected.
    let huge = json!({
        "clip_id": "clip_huge",
        "model_id": "sam2.1-hiera-tiny-int8",
        "license": "Apache-2.0",
        "width": 2048,
        "height": 2048,
        "frame_count": 40
    });
    assert!(parse_prompt_mask_request(&huge).is_err());

    // Out-of-bounds prompt coordinate must be rejected.
    let bad_pt = json!({
        "clip_id": "clip_bad",
        "model_id": "sam2.1-hiera-tiny-int8",
        "license": "Apache-2.0",
        "point_x_norm": 1.5
    });
    assert!(parse_prompt_mask_request(&bad_pt).is_err());
}
