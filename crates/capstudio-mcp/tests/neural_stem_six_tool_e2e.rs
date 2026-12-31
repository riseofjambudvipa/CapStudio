// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for the 24th MCP tool
//! `audio.neural_stem_six_remix`.

use capstudio_mcp::{
    capstudio_mcp_tools, execute_neural_stem_six_remix, parse_neural_stem_six_request,
    validate_neural_stem_six_firewall,
};
use serde_json::json;

#[test]
fn registry_contains_24th_tool_neural_stem_six_remix() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 25, "expected 25 CapStudio MCP tools");
    assert!(
        tools.iter().any(|t| t.name == "audio.neural_stem_six_remix"),
        "audio.neural_stem_six_remix must be registered"
    );
}

#[test]
fn positive_six_stem_duck_and_patch_preview_plus_unity_zero_lsb() {
    let req = parse_neural_stem_six_request(&json!({
        "clip_id": "clip_song_01",
        "model_id": "htdemucs-6s-int8",
        "license": "MIT",
        "guitar_gain": 0.65,
        "piano_gain": 0.80,
        "vocal_duck_db": 9.0,
        "emit_patch": true
    }))
    .expect("valid 6-stem request");

    let out = execute_neural_stem_six_remix(&req);
    assert_eq!(out["stem_count"], 6);
    assert_eq!(out["ram_within_mobile_cap"], true);
    assert_eq!(out["is_zero_lsb_bypass"], false);
    assert_eq!(out["vocal_duck_active"], true);
    assert!(out["dry_run_patch"].is_array());

    let unity = parse_neural_stem_six_request(&json!({
        "clip_id": "clip_song_01"
    }))
    .expect("default unity request");
    let unity_out = execute_neural_stem_six_remix(&unity);
    assert_eq!(unity_out["is_zero_lsb_bypass"], true);
    assert_eq!(unity_out["vocal_duck_active"], false);
}

#[test]
fn firewall_blocks_gpl_nc_mmaudio_homoglyphs_and_ram_overflow() {
    for (m, l) in [
        ("mmaudio-v2", "MIT"),
        ("audiocraft-large", "MIT"),
        ("htdemucs-6s-int8", "GPL-3.0"),
        ("htdemucs-6s-int8", "CC-BY-NC-4.0"),
        ("htdemucs-6s-int8\u{200B}", "MIT"),
    ] {
        assert!(
            validate_neural_stem_six_firewall(m, l).is_err(),
            "expected firewall block for {m} / {l}"
        );
        assert!(
            parse_neural_stem_six_request(&json!({
                "clip_id": "c1",
                "model_id": m,
                "license": l
            }))
            .is_err()
        );
    }

    assert!(
        parse_neural_stem_six_request(&json!({
            "clip_id": "c1",
            "estimated_ram_mib": 256
        }))
        .is_err()
    );
    assert!(
        parse_neural_stem_six_request(&json!({
            "clip_id": "c1",
            "vocal_duck_db": 36.0
        }))
        .is_err()
    );
    assert!(
        parse_neural_stem_six_request(&json!({
            "clip_id": "c1",
            "solo_stem": "kazoo"
        }))
        .is_err()
    );
}
