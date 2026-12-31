// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_mcp::{
    GaussianSplatMcpRequest, execute_gaussian_splat_render, parse_gaussian_splat_request,
    validate_realtime_speech_mcp_firewall,
};
use serde_json::json;

#[test]
fn gaussian_splat_firewall_fails_closed_on_direct_call_and_homoglyphs() {
    // Negative: direct struct call with blocked model/license must fail closed (not default to Apache-2.0).
    let blocked = GaussianSplatMcpRequest {
        scene_id: "scene_01".to_owned(),
        model_id: "inria-3dgs-v1".to_owned(),
        license: "CC-BY-NC-4.0".to_owned(),
        width: 1920,
        height: 1080,
        splat_count: 64,
        frame_count: 10,
        fps: 60.0,
        key_light_intensity: 0.85,
        rim_light_intensity: 0.25,
        bypass: false,
        include_dry_run_patch: true,
        target_track_id: "v2_3dgs".to_owned(),
        insert_at_frame: 0,
    };
    let out = execute_gaussian_splat_render(&blocked);
    assert_eq!(out["ok"], false);
    assert_eq!(out["blocked"], true);

    // Negative: non-ASCII homoglyph model_id must be rejected.
    let homoglyph = json!({
        "scene_id": "scene_02",
        "model_id": "gspl\u{0430}t-webgpu-v1",
        "license": "Apache-2.0",
        "splat_count": 64
    });
    assert!(parse_gaussian_splat_request(&homoglyph).is_err());

    // Negative: non-ASCII homoglyph in realtime speech firewall must be rejected.
    assert!(validate_realtime_speech_mcp_firewall("mm\u{0430}udio-v2", "Apache-2.0").is_err());

    // Positive: valid Apache-2.0 gsplat request parses and executes cleanly.
    let valid_args = json!({
        "scene_id": "scene_03",
        "model_id": "gsplat-webgpu-v1",
        "license": "Apache-2.0",
        "splat_count": 64,
        "frame_count": 12
    });
    let req = parse_gaussian_splat_request(&valid_args).expect("valid request");
    let res = execute_gaussian_splat_render(&req);
    assert_eq!(res["spdx_license"], "Apache-2.0");
    assert!(res["within_mobile_vram_cap"].as_bool().unwrap_or(false));
}
