// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for the 25th MCP tool
//! `media.semantic_broll_plan`.

use capstudio_mcp::{
    capstudio_mcp_tools, execute_semantic_broll_plan, parse_semantic_broll_request,
    validate_semantic_broll_firewall,
};
use serde_json::json;

#[test]
fn registry_contains_25th_tool_semantic_broll_plan() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 30, "expected 30 CapStudio MCP tools");
    assert!(
        tools.iter().any(|t| t.name == "media.semantic_broll_plan"),
        "media.semantic_broll_plan must be registered"
    );
}

#[test]
fn plans_beat_aligned_broll_and_zero_lsb_bypass_cleanly() {
    let req = parse_semantic_broll_request(&json!({
        "track_id": "v2_broll",
        "cue_queries": ["golden hour skyline", "barista latte art"],
        "min_cutaway_ms": 1200,
        "max_cutaway_ms": 3500,
        "min_gap_ms": 500,
        "snap_tolerance_ms": 180
    }))
    .expect("valid request");
    let out = execute_semantic_broll_plan(&req);
    assert_eq!(out["cutaway_count"], 2);
    assert_eq!(out["within_mobile_ram_cap"], true);
    assert_eq!(out["bypassed_zero_lsb"], false);
    assert_eq!(out["dry_run_patch"].as_array().map(Vec::len), Some(1));

    let bypass_req = parse_semantic_broll_request(&json!({
        "track_id": "v2_broll",
        "bypass": true
    }))
    .expect("valid bypass request");
    let bypass_out = execute_semantic_broll_plan(&bypass_req);
    assert_eq!(bypass_out["bypassed_zero_lsb"], true);
    assert_eq!(bypass_out["cutaway_count"], 0);
    assert_eq!(bypass_out["dry_run_patch"].as_array().map(Vec::len), Some(0));
}

#[test]
fn rejects_blocked_models_ram_overflow_and_invalid_bounds() {
    for (model, lic) in [
        ("apple/MobileCLIP-S2", "Apache-2.0"),
        ("EdgeSAM-Tiny", "MIT"),
        ("siglip2-base", "CC-BY-NC-4.0"),
        ("siglip2-base", "GPL-3.0"),
        ("siglip2-\u{0430}base", "Apache-2.0"),
    ] {
        assert!(validate_semantic_broll_firewall(model, lic).is_err());
        assert!(
            parse_semantic_broll_request(&json!({
                "track_id": "v2",
                "model_id": model,
                "license": lic
            }))
            .is_err()
        );
    }

    assert!(
        parse_semantic_broll_request(&json!({
            "track_id": "v2",
            "estimated_ram_mib": 256
        }))
        .is_err()
    );
    assert!(
        parse_semantic_broll_request(&json!({
            "track_id": "bad/track",
            "cue_queries": ["sunset"]
        }))
        .is_err()
    );
    assert!(
        parse_semantic_broll_request(&json!({
            "track_id": "v2",
            "min_cutaway_ms": 4000,
            "max_cutaway_ms": 2000
        }))
        .is_err()
    );
}
