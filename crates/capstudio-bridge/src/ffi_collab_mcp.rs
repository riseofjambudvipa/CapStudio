// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 16.6b:
//! - `capstudio_collab_review_branch_json`: Loro 1.0 CRDT live review branch comments,
//!   resolution toggling, and deterministic hex binary snapshot/delta convergence.
//! - `capstudio_mcp_telemetry_json`: Stateless MCP `2026-07-28` `server/discover`,
//!   FNV-1a ETag cacheable `tools/list`, and `io.modelcontextprotocol/tasks` orchestrator telemetry.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_collab::ReviewBranchDoc;
use capstudio_mcp::{
    McpTaskOrchestrator, capstudio_mcp_tools, capstudio_server_discover,
    handle_cacheable_tools_list,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_BINARY_HEX_BYTES: usize = 512 * 1024;
const MAX_BATCH_MUTATIONS: usize = 128;
const MAX_TASK_STEPS: usize = 64;

#[derive(Debug, Deserialize)]
struct CollabCommentInput {
    timeline_ms: u64,
    author: String,
    body: String,
    #[serde(default)]
    branch_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CollabResolveInput {
    comment_id: String,
    resolved: bool,
}

#[derive(Debug, Deserialize)]
struct CollabReviewBranchRequest {
    #[serde(default = "default_collab_action")]
    action: String,
    #[serde(default = "default_branch_name")]
    branch_name: String,
    #[serde(default)]
    peer_id: Option<u64>,
    #[serde(default)]
    snapshot_hex: Option<String>,
    #[serde(default)]
    delta_hex: Option<String>,
    #[serde(default)]
    timeline_ms: Option<u64>,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    comment_id: Option<String>,
    #[serde(default)]
    resolved: Option<bool>,
    #[serde(default)]
    add_comments: Vec<CollabCommentInput>,
    #[serde(default)]
    set_resolved: Vec<CollabResolveInput>,
    #[serde(default)]
    import_deltas_hex: Vec<String>,
}

fn default_collab_action() -> String {
    "snapshot".to_string()
}

fn default_branch_name() -> String {
    "main".to_string()
}

#[derive(Debug, Deserialize)]
struct McpTaskProbeSpec {
    tool_name: String,
    #[serde(default = "default_task_state")]
    target_state: String,
    #[serde(default)]
    progress_pct: u8,
    #[serde(default)]
    arguments: Value,
    #[serde(default)]
    result: Option<Value>,
    #[serde(default)]
    error_reason: Option<String>,
}

fn default_task_state() -> String {
    "queued".to_string()
}

#[derive(Debug, Deserialize)]
struct McpTelemetryRequest {
    #[serde(default)]
    if_none_match: Option<String>,
    #[serde(default = "default_max_active_tasks")]
    max_active_tasks: usize,
    #[serde(default)]
    tasks: Vec<McpTaskProbeSpec>,
}

fn default_max_active_tasks() -> usize {
    16
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn decode_hex(field: &str, raw: &str) -> Result<Vec<u8>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    if trimmed.len() > MAX_BINARY_HEX_BYTES * 2 {
        return Err(format!("{field} exceeds max byte limit"));
    }
    if !trimmed.len().is_multiple_of(2) {
        return Err(format!("{field} must have an even number of hex characters"));
    }
    let bytes = trimmed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let hi = hex_nibble(pair[0])
            .ok_or_else(|| format!("{field} contains invalid hex character"))?;
        let lo = hex_nibble(pair[1])
            .ok_or_else(|| format!("{field} contains invalid hex character"))?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn hydrate_review_doc(req: &CollabReviewBranchRequest) -> Result<ReviewBranchDoc, String> {
    if let Some(ref snap_hex) = req.snapshot_hex {
        let bytes = decode_hex("snapshot_hex", snap_hex)?;
        match req.peer_id {
            Some(peer_id) => ReviewBranchDoc::from_snapshot_with_peer_id(peer_id, &bytes)
                .map_err(|e| e.to_string()),
            None => ReviewBranchDoc::from_snapshot(&bytes).map_err(|e| e.to_string()),
        }
    } else {
        match req.peer_id {
            Some(peer_id) => ReviewBranchDoc::with_peer_id(peer_id, &req.branch_name)
                .map_err(|e| e.to_string()),
            None => ReviewBranchDoc::new(&req.branch_name).map_err(|e| e.to_string()),
        }
    }
}

fn handle_collab_review_branch(spec_json: &str) -> Result<String, String> {
    if spec_json.trim().is_empty() {
        return Err("collab review branch spec JSON must not be empty".to_string());
    }
    let req: CollabReviewBranchRequest = serde_json::from_str(spec_json)
        .map_err(|err| format!("invalid collab review branch JSON: {err}"))?;

    if req.add_comments.len() + req.set_resolved.len() + req.import_deltas_hex.len()
        > MAX_BATCH_MUTATIONS
    {
        return Err(format!(
            "batch mutations exceed max limit of {MAX_BATCH_MUTATIONS}"
        ));
    }

    let doc = hydrate_review_doc(&req)?;
    let before_vv = doc.version_vector();
    let mut created_comment_id: Option<String> = None;

    match req.action.trim() {
        "snapshot" => {}
        "add_comment" => {
            let timeline_ms = req
                .timeline_ms
                .ok_or_else(|| "add_comment requires timeline_ms".to_string())?;
            let author = req
                .author
                .as_deref()
                .ok_or_else(|| "add_comment requires author".to_string())?;
            let body = req
                .body
                .as_deref()
                .ok_or_else(|| "add_comment requires body".to_string())?;
            let id = doc
                .add_comment_on_branch(&req.branch_name, timeline_ms, author, body)
                .map_err(|e| e.to_string())?;
            created_comment_id = Some(id);
        }
        "set_resolved" => {
            let comment_id = req
                .comment_id
                .as_deref()
                .ok_or_else(|| "set_resolved requires comment_id".to_string())?;
            let resolved = req
                .resolved
                .ok_or_else(|| "set_resolved requires resolved boolean".to_string())?;
            doc.set_resolved(comment_id, resolved)
                .map_err(|e| e.to_string())?;
        }
        "merge_delta" => {
            let delta_hex = req
                .delta_hex
                .as_deref()
                .ok_or_else(|| "merge_delta requires delta_hex".to_string())?;
            let delta_bytes = decode_hex("delta_hex", delta_hex)?;
            doc.import_delta(&delta_bytes).map_err(|e| e.to_string())?;
        }
        other => {
            return Err(format!("unsupported collab review branch action `{other}`"));
        }
    }

    for delta_hex in &req.import_deltas_hex {
        let delta_bytes = decode_hex("import_deltas_hex", delta_hex)?;
        doc.import_delta(&delta_bytes).map_err(|e| e.to_string())?;
    }
    for item in &req.add_comments {
        let target_branch = item.branch_name.as_deref().unwrap_or(&req.branch_name);
        let id = doc
            .add_comment_on_branch(target_branch, item.timeline_ms, &item.author, &item.body)
            .map_err(|e| e.to_string())?;
        created_comment_id = Some(id);
    }
    for item in &req.set_resolved {
        doc.set_resolved(&item.comment_id, item.resolved)
            .map_err(|e| e.to_string())?;
    }

    let snapshot = doc.snapshot();
    let resolved_count = snapshot.comments.iter().filter(|c| c.resolved).count();
    let open_count = snapshot.comments.len().saturating_sub(resolved_count);
    let snapshot_bytes = doc.export_snapshot();
    let delta_bytes = doc.export_delta(&before_vv);

    Ok(json!({
        "ok": true,
        "peer_id": doc.peer_id(),
        "branch_name": snapshot.branch_name,
        "created_comment_id": created_comment_id,
        "open_count": open_count,
        "resolved_count": resolved_count,
        "comments": snapshot.comments,
        "snapshot_bytes": snapshot_bytes.len(),
        "snapshot_hex": encode_hex(&snapshot_bytes),
        "delta_bytes": delta_bytes.len(),
        "delta_hex": encode_hex(&delta_bytes),
    })
    .to_string())
}

fn handle_mcp_telemetry(spec_json: &str) -> Result<String, String> {
    if spec_json.trim().is_empty() {
        return Err("MCP telemetry spec JSON must not be empty".to_string());
    }
    let req: McpTelemetryRequest = serde_json::from_str(spec_json)
        .map_err(|err| format!("invalid MCP telemetry JSON: {err}"))?;

    if req.tasks.len() > MAX_TASK_STEPS {
        return Err(format!("tasks count exceeds max limit of {MAX_TASK_STEPS}"));
    }

    let tools = capstudio_mcp_tools();
    let discover = capstudio_server_discover();
    let tools_list = handle_cacheable_tools_list(&tools, req.if_none_match.as_deref());
    let mut orchestrator =
        McpTaskOrchestrator::new(req.max_active_tasks).map_err(|e| e.to_string())?;

    for step in &req.tasks {
        let record = orchestrator
            .enqueue_task(&step.tool_name, step.arguments.clone())
            .map_err(|e| e.to_string())?;
        let task_id = record.task_id;
        match step.target_state.trim().to_ascii_lowercase().as_str() {
            "queued" => {}
            "running" => {
                orchestrator
                    .start_task(&task_id)
                    .map_err(|e| e.to_string())?;
                if step.progress_pct > 0 {
                    orchestrator
                        .update_progress(&task_id, step.progress_pct)
                        .map_err(|e| e.to_string())?;
                }
            }
            "completed" => {
                orchestrator
                    .start_task(&task_id)
                    .map_err(|e| e.to_string())?;
                if step.progress_pct > 0 && step.progress_pct < 100 {
                    orchestrator
                        .update_progress(&task_id, step.progress_pct)
                        .map_err(|e| e.to_string())?;
                }
                let result = step
                    .result
                    .clone()
                    .unwrap_or_else(|| json!({"status": "ok"}));
                orchestrator
                    .complete_task(&task_id, result)
                    .map_err(|e| e.to_string())?;
            }
            "failed" => {
                let reason = step
                    .error_reason
                    .as_deref()
                    .unwrap_or("task execution failed");
                orchestrator
                    .fail_task(&task_id, reason)
                    .map_err(|e| e.to_string())?;
            }
            "cancelled" => {
                orchestrator
                    .cancel_task(&task_id)
                    .map_err(|e| e.to_string())?;
            }
            other => {
                return Err(format!("unsupported MCP task target_state `{other}`"));
            }
        }
    }

    let tasks = orchestrator.list_tasks();
    let active_tasks = orchestrator.active_count();
    let completed_tasks = tasks
        .iter()
        .filter(|t| t.state == capstudio_mcp::AsyncTaskState::Completed)
        .count();

    Ok(json!({
        "ok": true,
        "discover": discover,
        "tools_list": {
            "etag": tools_list.etag,
            "ttlMs": tools_list.ttl_ms,
            "cacheScope": tools_list.cache_scope,
            "notModified": tools_list.not_modified,
            "toolCount": tools.len(),
            "returnedToolCount": tools_list.tools.as_ref().map_or(0, Vec::len),
        },
        "tasks_summary": {
            "maxActiveTasks": req.max_active_tasks,
            "activeTasks": active_tasks,
            "completedTasks": completed_tasks,
            "totalTasks": tasks.len(),
        },
        "tasks": tasks,
    })
    .to_string())
}

/// Executes Loro `1.0` live review branch CRDT comment & binary delta sync operations.
///
/// # Safety
/// `spec_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_collab_review_branch_json(
    spec_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if spec_json.is_null() {
            return error_json("spec_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let bytes = unsafe { CStr::from_ptr(spec_json) }.to_bytes();
        if bytes.len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
            return error_json("spec_json exceeds FFI payload size limit");
        }
        let Ok(spec) = std::str::from_utf8(bytes) else {
            return error_json("spec_json must be valid UTF-8");
        };
        match handle_collab_review_branch(spec) {
            Ok(payload) => into_c_string(&payload),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught inside capstudio_collab_review_branch_json"),
    }
}

/// Probes stateless MCP `2026-07-28` `server/discover`, ETag `tools/list`, and `tasks` telemetry.
///
/// # Safety
/// `spec_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_mcp_telemetry_json(spec_json: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if spec_json.is_null() {
            return error_json("spec_json pointer must not be null");
        }
        // SAFETY: Caller guarantees a valid NUL-terminated C string when non-null.
        let bytes = unsafe { CStr::from_ptr(spec_json) }.to_bytes();
        if bytes.len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
            return error_json("spec_json exceeds FFI payload size limit");
        }
        let Ok(spec) = std::str::from_utf8(bytes) else {
            return error_json("spec_json must be valid UTF-8");
        };
        match handle_mcp_telemetry(spec) {
            Ok(payload) => into_c_string(&payload),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught inside capstudio_mcp_telemetry_json"),
    }
}
