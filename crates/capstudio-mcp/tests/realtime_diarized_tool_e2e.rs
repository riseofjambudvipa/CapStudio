// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_mcp::{
    capstudio_mcp_tools, execute_realtime_diarized_tool, parse_realtime_diarized_request,
};
use serde_json::json;

#[test]
fn realtime_diarized_tool_is_29th_and_emits_rfc6902_patch() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 29);
    assert!(tools.iter().any(|t| t.name == "audio.realtime_diarized_index"));

    let req = parse_realtime_diarized_request(&json!({
        "media_id": "podcast_ep_04",
        "model_id": "voxtral-mini-4b-realtime-int8",
        "license": "Apache-2.0",
        "estimated_ram_mib": 118,
        "chunk_ms": 80,
        "chunk_count": 8,
        "max_speakers": 3,
        "language_tag": "hi",
        "emit_patch": true
    }))
    .expect("valid request");
    let out = execute_realtime_diarized_tool(&req).expect("tool executes");
    assert_eq!(out["tool"], "audio.realtime_diarized_index");
    assert_eq!(out["meets_sub_200ms_sla"], true);
    assert_eq!(out["is_zero_lsb_bypass"], false);
    assert_eq!(
        out["dry_run_patch"][0]["path"],
        "/media/podcast_ep_04/diarized_fts_index"
    );
}

#[test]
fn realtime_diarized_tool_blocks_nc_models_ram_sla_and_pointer_injection() {
    assert!(
        parse_realtime_diarized_request(&json!({
            "model_id": "voxtral-nc-4b",
            "license": "Apache-2.0"
        }))
        .is_err()
    );
    assert!(
        parse_realtime_diarized_request(&json!({
            "model_id": "voxtral-mini-4b-realtime-int8",
            "license": "CC-BY-NC-4.0"
        }))
        .is_err()
    );
    assert!(
        parse_realtime_diarized_request(&json!({
            "estimated_ram_mib": 256
        }))
        .is_err()
    );
    assert!(
        parse_realtime_diarized_request(&json!({
            "chunk_ms": 195
        }))
        .is_err()
    );
    assert!(
        parse_realtime_diarized_request(&json!({
            "media_id": "../bad/path"
        }))
        .is_err()
    );
}
