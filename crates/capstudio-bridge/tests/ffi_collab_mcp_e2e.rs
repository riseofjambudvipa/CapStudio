// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for Milestone 16.6b C-ABI exports:
//! `capstudio_collab_review_branch_json` (Loro 1.0 CRDT live review branch)
//! and `capstudio_mcp_telemetry_json` (Stateless MCP 2026-07-28 discover & tasks).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{capstudio_collab_review_branch_json, capstudio_mcp_telemetry_json};
use serde_json::{Value, json};

fn take_json(ptr: *mut c_char) -> Value {
    assert!(!ptr.is_null(), "FFI returned null pointer");
    // SAFETY: Pointer was allocated by capstudio-bridge and is freed below.
    let s = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("FFI returned invalid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&s).expect("FFI returned invalid JSON")
}

fn call_collab(spec: &Value) -> Value {
    let raw = CString::new(spec.to_string()).expect("valid CString");
    take_json(unsafe { capstudio_collab_review_branch_json(raw.as_ptr()) })
}

fn call_mcp(spec: &Value) -> Value {
    let raw = CString::new(spec.to_string()).expect("valid CString");
    take_json(unsafe { capstudio_mcp_telemetry_json(raw.as_ptr()) })
}

#[test]
fn loro_review_branch_two_peer_crdt_convergence_and_resolve_roundtrip() {
    // Peer A initializes branch and adds a comment at 1200ms.
    let peer_a = call_collab(&json!({
        "action": "add_comment",
        "branch_name": "review/cut-v2",
        "peer_id": 101,
        "timeline_ms": 1200,
        "author": "Aarav",
        "body": "Tighten intro hook by 6 frames"
    }));
    assert_eq!(peer_a["ok"], true, "peer_a failed: {peer_a}");
    assert_eq!(peer_a["branch_name"], "review/cut-v2");
    assert_eq!(peer_a["open_count"], 1);
    assert_eq!(peer_a["resolved_count"], 0);
    let comment_a_id = peer_a["created_comment_id"].as_str().expect("comment_a_id");
    let snap_a_hex = peer_a["snapshot_hex"].as_str().expect("snap_a_hex");

    // Peer B forks from Peer A's snapshot and adds a second comment at 3400ms.
    let peer_b = call_collab(&json!({
        "action": "add_comment",
        "branch_name": "review/cut-v2",
        "peer_id": 202,
        "snapshot_hex": snap_a_hex,
        "timeline_ms": 3400,
        "author": "Meera",
        "body": "Boost voice bus +1.5 LUFS"
    }));
    assert_eq!(peer_b["ok"], true, "peer_b failed: {peer_b}");
    assert_eq!(peer_b["open_count"], 2);
    let delta_b_hex = peer_b["delta_hex"].as_str().expect("delta_b_hex");
    assert!(!delta_b_hex.is_empty());

    // Concurrently, Peer A resolves its own comment.
    let peer_a_resolved = call_collab(&json!({
        "action": "set_resolved",
        "peer_id": 101,
        "snapshot_hex": snap_a_hex,
        "comment_id": comment_a_id,
        "resolved": true
    }));
    assert_eq!(peer_a_resolved["ok"], true);
    assert_eq!(peer_a_resolved["open_count"], 0);
    assert_eq!(peer_a_resolved["resolved_count"], 1);
    let delta_a_resolve_hex = peer_a_resolved["delta_hex"].as_str().expect("delta_a_hex");

    // Merge Peer B's delta into Peer A, and Peer A's resolve delta into Peer B.
    let merged_a = call_collab(&json!({
        "action": "merge_delta",
        "peer_id": 101,
        "snapshot_hex": peer_a_resolved["snapshot_hex"],
        "delta_hex": delta_b_hex
    }));
    let merged_b = call_collab(&json!({
        "action": "merge_delta",
        "peer_id": 202,
        "snapshot_hex": peer_b["snapshot_hex"],
        "delta_hex": delta_a_resolve_hex
    }));

    assert_eq!(merged_a["ok"], true);
    assert_eq!(merged_b["ok"], true);
    assert_eq!(merged_a["comments"], merged_b["comments"]);
    assert_eq!(merged_a["open_count"], 1);
    assert_eq!(merged_a["resolved_count"], 1);
}

#[test]
fn loro_review_branch_fails_closed_on_null_corrupt_hex_and_missing_comment() {
    let null_resp = take_json(unsafe { capstudio_collab_review_branch_json(ptr::null()) });
    assert_eq!(null_resp["ok"], false);

    let corrupt_hex = call_collab(&json!({
        "action": "merge_delta",
        "branch_name": "main",
        "delta_hex": "zzzz_not_hex"
    }));
    assert_eq!(corrupt_hex["ok"], false);

    let corrupt_loro = call_collab(&json!({
        "action": "merge_delta",
        "branch_name": "main",
        "delta_hex": "deadbeef"
    }));
    assert_eq!(corrupt_loro["ok"], false);

    let empty_body = call_collab(&json!({
        "action": "add_comment",
        "branch_name": "main",
        "timeline_ms": 500,
        "author": "QA",
        "body": "   "
    }));
    assert_eq!(empty_body["ok"], false);

    let unknown_resolve = call_collab(&json!({
        "action": "set_resolved",
        "branch_name": "main",
        "comment_id": "rc:999:0:0",
        "resolved": true
    }));
    assert_eq!(unknown_resolve["ok"], false);
}

#[test]
fn mcp_telemetry_discover_etag_cache_and_tasks_lifecycle() {
    let initial = call_mcp(&json!({
        "max_active_tasks": 8,
        "tasks": [
            {
                "tool_name": "timeline.transcribe",
                "target_state": "running",
                "progress_pct": 65,
                "arguments": {"language": "hi-en"}
            },
            {
                "tool_name": "export.hdr10",
                "target_state": "completed",
                "progress_pct": 100,
                "result": {"codec": "av1_10bit"}
            },
            {
                "tool_name": "collab.review",
                "target_state": "cancelled"
            }
        ]
    }));
    assert_eq!(initial["ok"], true, "initial failed: {initial}");
    assert_eq!(initial["discover"]["protocolVersion"], "2026-07-28");
    assert_eq!(initial["discover"]["stateless"], true);
    assert_eq!(initial["tools_list"]["notModified"], false);
    assert!(initial["tools_list"]["toolCount"].as_u64().unwrap_or(0) >= 1);
    assert_eq!(initial["tasks_summary"]["activeTasks"], 1);
    assert_eq!(initial["tasks_summary"]["completedTasks"], 1);
    assert_eq!(initial["tasks_summary"]["totalTasks"], 3);

    // Conditional ETag 304 cache hit check.
    let etag = initial["discover"]["toolsCache"]["etag"]
        .as_str()
        .expect("etag");
    let cached = call_mcp(&json!({
        "if_none_match": etag,
        "max_active_tasks": 4,
        "tasks": []
    }));
    assert_eq!(cached["ok"], true);
    assert_eq!(cached["tools_list"]["notModified"], true);
    assert_eq!(cached["tools_list"]["returnedToolCount"], 0);
}

#[test]
fn mcp_telemetry_fails_closed_on_null_zero_capacity_and_bad_state() {
    let null_resp = take_json(unsafe { capstudio_mcp_telemetry_json(ptr::null()) });
    assert_eq!(null_resp["ok"], false);

    let zero_cap = call_mcp(&json!({
        "max_active_tasks": 0,
        "tasks": []
    }));
    assert_eq!(zero_cap["ok"], false);

    let bad_state = call_mcp(&json!({
        "max_active_tasks": 4,
        "tasks": [{"tool_name": "timeline.cut", "target_state": "exploded"}]
    }));
    assert_eq!(bad_state["ok"], false);
}
