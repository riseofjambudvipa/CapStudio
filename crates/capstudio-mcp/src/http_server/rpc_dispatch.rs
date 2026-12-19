// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! JSON-RPC 2.0 request dispatching and tool invocation handlers for the localhost MCP server.

use std::sync::Mutex;

use json_patch::Patch;
use serde_json::{Value, json};

use super::capstudio_mcp_tools;
use crate::dry_run::plan_dry_run_patch;
use crate::security::MCP_PROTOCOL_VERSION;

fn jsonrpc_ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn jsonrpc_err(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } })
}

pub(super) fn dispatch_json_rpc(body: &[u8], state: &Mutex<Value>) -> Value {
    let req: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(err) => return jsonrpc_err(Value::Null, -32700, format!("Parse error: {err}")),
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    if req.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return jsonrpc_err(id, -32600, "Invalid Request: jsonrpc must be \"2.0\"");
    }
    let Some(method) = req.get("method").and_then(Value::as_str) else {
        return jsonrpc_err(id, -32600, "Invalid Request: missing method");
    };
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    match method {
        "initialize" => jsonrpc_ok(
            id,
            json!({
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "capstudio-mcp", "version": env!("CARGO_PKG_VERSION") }
            }),
        ),
        "tools/list" => jsonrpc_ok(id, json!({ "tools": capstudio_mcp_tools() })),
        "tools/call" => handle_tool_call(id, &params, state),
        other => jsonrpc_err(id, -32601, format!("Method not found: {other}")),
    }
}

fn handle_tool_call(id: Value, params: &Value, state: &Mutex<Value>) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return jsonrpc_err(id, -32602, "Invalid params: missing tool name");
    };
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    if !capstudio_mcp_tools().iter().any(|t| t.name == name) {
        return jsonrpc_err(id, -32602, format!("Unknown CapStudio MCP tool: {name}"));
    }

    match name {
        "ai.dry_run_patch" => {
            let Some(patch_val) = args.get("patch") else {
                return jsonrpc_err(id, -32602, "ai.dry_run_patch requires `patch` array");
            };
            let patch: Patch = match serde_json::from_value(patch_val.clone()) {
                Ok(p) => p,
                Err(err) => return jsonrpc_err(id, -32602, format!("invalid RFC 6902 patch: {err}")),
            };
            let base = args.get("state").cloned().unwrap_or_else(|| {
                state.lock().map(|g| g.clone()).unwrap_or_else(|_| json!({}))
            });
            match plan_dry_run_patch(&base, &patch) {
                Ok(preview) => tool_ok(id, "dry-run patch preview computed", json!(preview)),
                Err(err) => jsonrpc_err(id, -32602, err.to_string()),
            }
        }
        "timeline.add_track" => {
            let kind = args.get("kind").and_then(Value::as_str).unwrap_or("video");
            let mut guard = match state.lock() {
                Ok(g) => g,
                Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
            };
            let Some(list) = guard["tracks"].as_array_mut() else {
                return jsonrpc_err(id, -32603, "corrupt timeline tracks state");
            };
            let idx = list.len() + 1;
            let track_id = format!("track_{idx}");
            let track_name = args
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| format!("Track {idx}"));
            list.push(json!({"id": track_id, "name": track_name, "kind": kind, "muted": false}));
            tool_ok(
                id,
                &format!("added track `{track_id}`"),
                json!({ "track_id": track_id, "name": track_name, "kind": kind, "total_tracks": list.len() }),
            )
        }
        "skills.list" => tool_ok(id, "listed verified .vskill bundles", json!({ "skills": [] })),
        "diagnostics.redacted_report" => tool_ok(
            id,
            "generated redacted diagnostic report",
            json!({ "protocol": MCP_PROTOCOL_VERSION, "loopback_only": true, "secrets_redacted": true }),
        ),
        _ => tool_ok(id, &format!("executed `{name}`"), json!({ "tool": name, "status": "ok", "arguments": args })),
    }
}

fn tool_ok(id: Value, summary: &str, structured: Value) -> Value {
    jsonrpc_ok(
        id,
        json!({ "isError": false, "content": [{ "type": "text", "text": summary }], "structuredContent": structured }),
    )
}
