// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_mcp::{
    DUBBING_BATCH_PLAN_TOOL_NAME, DubbingBatchToolRequest, capstudio_mcp_tools,
    execute_dubbing_timeline_tool, parse_dubbing_timeline_request,
};
use serde_json::json;

#[test]
fn dubbing_timeline_tool_is_30th_and_emits_rfc6902_patch() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 30);
    assert!(tools.iter().any(|t| t.name == DUBBING_BATCH_PLAN_TOOL_NAME));

    let req = parse_dubbing_timeline_request(&json!({
        "project_id": "proj_global_launch",
        "model_id": "musetalk-1.5-int8",
        "license": "Apache-2.0",
        "estimated_ram_mib": 118,
        "target_locales": ["hi-IN", "es-ES", "ar-SA"],
        "segment_count": 4,
        "avg_source_ms": 2000.0,
        "avg_target_ms": 2050.0,
        "fps": 30.0,
        "bypass": false
    }))
    .expect("valid request");

    let out = execute_dubbing_timeline_tool(&req).expect("tool executes");
    assert_eq!(out["tool"], DUBBING_BATCH_PLAN_TOOL_NAME);
    assert_eq!(out["dry_run"], true);
    assert_eq!(out["license"], "Apache-2.0");
    assert_eq!(out["total_lipsync_frames"], 720);
    assert_eq!(
        out["rfc6902_patch"][0]["path"],
        "/tracks/dubbing_timeline/proj_global_launch"
    );
}

#[test]
fn dubbing_timeline_tool_blocks_nc_models_ram_and_pointer_injection() {
    for bad in [
        json!({ "model_id": "wav2lip-gan", "license": "Apache-2.0" }),
        json!({ "model_id": "SadTalker", "license": "MIT" }),
        json!({ "model_id": "musetalk-1.5-int8", "license": "CC-BY-NC-4.0" }),
        json!({ "model_id": "musetalk-\u{0430}pache", "license": "Apache-2.0" }),
        json!({ "estimated_ram_mib": 129 }),
        json!({ "project_id": "../escape" }),
        json!({ "target_locales": [] }),
    ] {
        assert!(
            parse_dubbing_timeline_request(&bad).is_err(),
            "expected rejection for {bad}"
        );
    }

    // Direct execute_dubbing_timeline_tool must also fail closed on forged RFC 6901 project_id.
    let forged = DubbingBatchToolRequest {
        project_id: "a/b~0".to_owned(),
        model_id: "musetalk-1.5-int8".to_owned(),
        license: "Apache-2.0".to_owned(),
        estimated_ram_mib: 118,
        target_locales: vec!["hi-IN".to_owned()],
        segment_count: 2,
        avg_source_ms: 1_500.0,
        avg_target_ms: 1_500.0,
        fps: 30.0,
        bypass: false,
    };
    assert!(execute_dubbing_timeline_tool(&forged).is_err());
}
