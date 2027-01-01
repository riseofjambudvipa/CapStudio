// SPDX-License-Identifier: Apache-2.0

use capstudio_mcp::{
    DubbingShotKind, capstudio_mcp_tools, execute_dubbing_lipsync, parse_dubbing_lipsync_request,
    validate_dubbing_lipsync_firewall,
};
use serde_json::json;

#[test]
fn mcp_tool_catalog_exposes_19_tools_including_dubbing_lipsync() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 30);
    assert!(tools.iter().any(|t| t.name == "localization.dubbing_lipsync"));
}

#[test]
fn dubbing_lipsync_plans_close_up_and_voice_over_bypass_with_patch() {
    let req = parse_dubbing_lipsync_request(&json!({
        "clip_id": "clip_intro_01",
        "target_locale": "hi-IN",
        "source_duration_ms": 2000.0,
        "target_duration_ms": 2300.0,
        "shot_type": "close_up",
        "blend_strength": 0.85,
        "model_id": "musetalk-1.5-int8",
        "license": "Apache-2.0"
    }))
    .expect("valid close_up request");

    assert_eq!(req.shot_type, DubbingShotKind::CloseUp);
    let out = execute_dubbing_lipsync(&req);
    assert_eq!(out["zero_lsb_video_bypass"], json!(false));
    assert_eq!(out["dry_run_patch"].as_array().map(Vec::len), Some(1));

    let vo_req = parse_dubbing_lipsync_request(&json!({
        "clip_id": "clip_vo_02",
        "target_locale": "ar-SA",
        "source_duration_ms": 1500.0,
        "target_duration_ms": 1800.0,
        "shot_type": "voice_over",
        "emit_patch": false
    }))
    .expect("valid voice_over request");
    let vo_out = execute_dubbing_lipsync(&vo_req);
    assert_eq!(vo_out["zero_lsb_video_bypass"], json!(true));
    assert_eq!(vo_out["lipsync_blend"], json!(0.0));
    assert_eq!(vo_out["dry_run_patch"].as_array().map(Vec::len), Some(0));
}

#[test]
fn firewall_blocks_restricted_models_separator_evasion_and_invalid_inputs() {
    assert!(validate_dubbing_lipsync_firewall("wav2lip-gan", "Apache-2.0").is_err());
    assert!(validate_dubbing_lipsync_firewall("Sad_Talker.v2", "Apache-2.0").is_err());
    assert!(validate_dubbing_lipsync_firewall("Live-Portrait", "Apache-2.0").is_err());
    assert!(validate_dubbing_lipsync_firewall("Latent Sync", "Apache-2.0").is_err());
    assert!(validate_dubbing_lipsync_firewall("musetalk-1.5-int8", "GPL-3.0").is_err());
    assert!(validate_dubbing_lipsync_firewall("musetalk-1.5-int8", "CC-BY-NC-4.0").is_err());

    assert!(parse_dubbing_lipsync_request(&json!({
        "clip_id": "",
        "target_locale": "hi-IN",
        "source_duration_ms": 1000.0,
        "target_duration_ms": 1000.0
    }))
    .is_err());

    assert!(parse_dubbing_lipsync_request(&json!({
        "clip_id": "c1",
        "target_locale": "en",
        "source_duration_ms": 5.0,
        "target_duration_ms": 1000.0
    }))
    .is_err());
}
