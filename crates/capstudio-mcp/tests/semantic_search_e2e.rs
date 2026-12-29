// SPDX-License-Identifier: Apache-2.0
//! End-to-end tests for the `media.semantic_search` MCP tool (Hybrid RRF + RFC 6902 dry-run patch).

use std::io::{Read, Write};
use std::net::TcpStream;

use capstudio_mcp::{
    LocalMcpHttpServer, MCP_PROTOCOL_VERSION, SemanticSearchMode, capstudio_mcp_tools,
    execute_semantic_search, parse_semantic_search_request,
};
use serde_json::{Value, json};

fn send_rpc(port: u16, session_id: &str, body: &Value) -> Value {
    let payload = body.to_string();
    let req = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://localhost:{port}\r\nContent-Type: application/json\r\nMcp-Protocol-Version: {MCP_PROTOCOL_VERSION}\r\nMcp-Session-Id: {session_id}\r\nContent-Length: {}\r\n\r\n{}",
        payload.len(),
        payload
    );
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect loopback MCP");
    stream.write_all(req.as_bytes()).expect("write request");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("read response");
    let (_, json_body) = raw.split_once("\r\n\r\n").expect("HTTP separator");
    serde_json::from_str(json_body).expect("valid JSON-RPC response")
}

#[test]
fn semantic_search_tool_is_registered_and_dispatched_over_loopback_http() {
    assert!(capstudio_mcp_tools().iter().any(|t| t.name == "media.semantic_search"));

    let server = LocalMcpHttpServer::bind_loopback(0, "session_semantic_test_0001".to_string())
        .expect("bind loopback server");
    let handle = server.spawn().expect("spawn server");
    let port = handle.local_addr().port();

    let resp = send_rpc(
        port,
        "session_semantic_test_0001",
        &json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "media.semantic_search",
                "arguments": {
                    "project_id": "proj_vlog_01",
                    "query": "sunset beach",
                    "top_k": 5,
                    "mode": "hybrid"
                }
            }
        }),
    );

    let structured = &resp["result"]["structuredContent"];
    assert_eq!(structured["model_id"], "siglip2-base-patch16-int8");
    assert_eq!(structured["project_id"], "proj_vlog_01");
    assert_eq!(structured["indexed_keyframes_scanned"], 0);
}

#[test]
fn semantic_search_executes_hybrid_rrf_and_builds_dry_run_broll_patch() {
    let state = json!({
        "tracks": [{ "id": "v2_broll", "kind": "video" }],
        "clips": [],
        "media_index": [
            {
                "media_id": "clip_sunset",
                "scene_cut_index": 0,
                "timestamp_ms": 14_200,
                "duration_ms": 4_000,
                "visual_tags": "golden hour sunset beach ocean waves silhouette",
                "transcript": "we watched the sunset over the calm beach"
            },
            {
                "media_id": "clip_studio",
                "scene_cut_index": 1,
                "timestamp_ms": 3_000,
                "duration_ms": 2_500,
                "visual_tags": "studio desk microphone podcast lighting",
                "transcript": "testing audio levels inside the studio"
            }
        ]
    });

    let req = parse_semantic_search_request(&json!({
        "project_id": "proj_vlog_01",
        "query": "sunset beach",
        "top_k": 5,
        "mode": "hybrid",
        "include_dry_run_patch": true,
        "target_track_id": "v2_broll",
        "insert_at_frame": 120
    }))
    .expect("valid semantic search request");

    let structured = execute_semantic_search(&req, &state);
    assert_eq!(structured["indexed_keyframes_scanned"], 2);
    let results = structured["results"].as_array().expect("results array");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["media_id"], "clip_sunset");
    assert_eq!(results[0]["timestamp_ms"], 14_200);
    let patch = structured["dry_run_patch"].as_array().expect("dry_run_patch");
    assert_eq!(patch.len(), 1);
    assert_eq!(patch[0]["op"], "add");
    assert_eq!(patch[0]["value"]["track_id"], "v2_broll");
    assert_eq!(patch[0]["value"]["start_frame"], 120);
}

#[test]
fn semantic_search_rejects_invalid_arguments_fail_closed() {
    assert!(parse_semantic_search_request(&json!({"project_id": "", "query": "dog"})).is_err());
    assert!(parse_semantic_search_request(&json!({"project_id": "p1", "query": "   "})).is_err());
    assert!(parse_semantic_search_request(&json!({"project_id": "p1", "query": "dog", "top_k": 0})).is_err());
    assert!(parse_semantic_search_request(&json!({"project_id": "p1", "query": "dog", "top_k": 51})).is_err());
    assert!(parse_semantic_search_request(&json!({"project_id": "p1", "query": "dog", "mode": "cloud"})).is_err());

    let req = parse_semantic_search_request(&json!({
        "project_id": "p1",
        "query": "podcast",
        "mode": "transcript"
    }))
    .expect("valid request");
    assert_eq!(req.mode, SemanticSearchMode::Transcript);
    let out = execute_semantic_search(&req, &json!({ "media_index": [] }));
    assert_eq!(out["results"].as_array().expect("array").len(), 0);
}
