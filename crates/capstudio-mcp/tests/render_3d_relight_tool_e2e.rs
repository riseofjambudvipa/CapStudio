// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_mcp::{
    capstudio_mcp_tools, execute_render_3d_relight_tool, parse_render_3d_relight_request,
};
use serde_json::json;

#[test]
fn render_3d_relight_tool_is_28th_and_emits_rfc6902_patch() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 29);
    assert!(tools.iter().any(|t| t.name == "scene.render_3d_relight"));

    let req = parse_render_3d_relight_request(&json!({
        "scene_id": "hero_stage_01",
        "model_id": "gsplat-webgpu-v1",
        "license": "Apache-2.0",
        "estimated_vram_mib": 96,
        "splat_count": 2048,
        "frame_count": 16,
        "key_kelvin": 3200.0,
        "cutaway_plane_x": 0.5,
        "emit_patch": true
    }))
    .expect("valid request");
    let out = execute_render_3d_relight_tool(&req).expect("tool executes");
    assert_eq!(out["tool"], "scene.render_3d_relight");
    assert_eq!(out["meets_100fps_budget"], true);
    assert_eq!(out["is_zero_lsb_bypass"], false);
    assert_eq!(out["cutaway_enabled"], true);
    assert_eq!(
        out["dry_run_patch"][0]["path"],
        "/scenes/hero_stage_01/splat_studio_relight"
    );
}

#[test]
fn render_3d_relight_tool_blocks_inria_gpl_vram_and_pointer_injection() {
    assert!(
        parse_render_3d_relight_request(&json!({
            "model_id": "inria-3dgs-v1",
            "license": "Apache-2.0"
        }))
        .is_err()
    );
    assert!(
        parse_render_3d_relight_request(&json!({
            "model_id": "gsplat-webgpu-v1",
            "license": "CC-BY-NC-4.0"
        }))
        .is_err()
    );
    assert!(
        parse_render_3d_relight_request(&json!({
            "model_id": "gsplat-webgpu-v1",
            "license": "Apache-2.0",
            "estimated_vram_mib": 256
        }))
        .is_err()
    );
    assert!(
        parse_render_3d_relight_request(&json!({
            "scene_id": "../escape/path"
        }))
        .is_err()
    );
}
