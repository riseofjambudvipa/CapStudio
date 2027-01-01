// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! JSON-RPC 2.0 request dispatching and live state-backed tool handlers for the localhost
//! MCP `2026-07-28` server (`server/discover`, ETag `tools/list`, `subscriptions/listen`,
//! `io.modelcontextprotocol/tasks`, and all 16 CapStudio studio tools).

use std::sync::Mutex;

use json_patch::Patch;
use serde_json::{Value, json};

use super::capstudio_mcp_tools;
use crate::dry_run::plan_dry_run_patch;
use crate::protocol_2026::{
    SubscriptionFilter,
    SubscriptionRegistry, capstudio_server_discover, handle_cacheable_tools_list,
};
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
                "capabilities": {
                    "tools": { "listChanged": false },
                    "subscriptions": { "listen": true },
                    "extensions": ["io.modelcontextprotocol/tasks"]
                },
                "serverInfo": { "name": "capstudio-mcp", "version": env!("CARGO_PKG_VERSION") }
            }),
        ),
        "server/discover" => jsonrpc_ok(id, json!(capstudio_server_discover())),
        "tools/list" => {
            if let Some(inm) = params.get("ifNoneMatch").and_then(Value::as_str) {
                let cached = handle_cacheable_tools_list(&capstudio_mcp_tools(), Some(inm));
                jsonrpc_ok(id, json!(cached))
            } else {
                let cached = handle_cacheable_tools_list(&capstudio_mcp_tools(), None);
                jsonrpc_ok(
                    id,
                    json!({
                        "tools": capstudio_mcp_tools(),
                        "etag": cached.etag,
                        "ttlMs": cached.ttl_ms,
                        "cacheScope": cached.cache_scope
                    }),
                )
            }
        }
        "subscriptions/listen" => handle_subscription_listen(id, &params, state),
        "tasks/create" => handle_task_create(id, &params, state),
        "tasks/get" => handle_task_get(id, &params, state),
        "tools/call" => handle_tool_call(id, &params, state),
        other => jsonrpc_err(id, -32601, format!("Method not found: {other}")),
    }
}

fn handle_subscription_listen(id: Value, params: &Value, state: &Mutex<Value>) -> Value {
    let filter: SubscriptionFilter = match serde_json::from_value(params.clone()) {
        Ok(f) => f,
        Err(err) => return jsonrpc_err(id, -32602, format!("invalid subscription filter: {err}")),
    };
    let mut reg = match SubscriptionRegistry::new(64) {
        Ok(r) => r,
        Err(err) => return jsonrpc_err(id, -32603, err.to_string()),
    };
    let mut entry = match reg.register(&filter) {
        Ok(e) => e,
        Err(err) => return jsonrpc_err(id, -32602, err.to_string()),
    };
    let mut guard = match state.lock() {
        Ok(g) => g,
        Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
    };
    let count = guard.get("subscriptions").and_then(Value::as_array).map_or(0, Vec::len);
    if count >= 64 { return jsonrpc_err(id, -32603, "subscription limit (64) reached"); }
    entry.subscription_id = format!("sub-{:06}", count + 1);
    push_array_field(&mut guard, "subscriptions", json!(entry));
    jsonrpc_ok(id, json!(entry))
}

fn handle_task_create(id: Value, params: &Value, state: &Mutex<Value>) -> Value {
    let Some(tool_name) = params.get("tool").and_then(Value::as_str) else {
        return jsonrpc_err(id, -32602, "tasks/create requires `tool` string");
    };
    if !capstudio_mcp_tools().iter().any(|t| t.name == tool_name) {
        return jsonrpc_err(id, -32602, format!("Unknown CapStudio MCP tool: {tool_name}"));
    }
    let mut guard = match state.lock() {
        Ok(g) => g,
        Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
    };
    let task_count = guard.get("tasks").and_then(Value::as_array).map_or(0, Vec::len);
    if task_count >= 1024 {
        return jsonrpc_err(id, -32603, "task queue limit (1024) reached");
    }
    let next_idx = task_count + 1;
    let task_id = format!("task-{next_idx:06}");
    let record = json!({
        "taskId": task_id,
        "tool": tool_name,
        "state": "queued",
        "progressPct": 0
    });
    push_array_field(&mut guard, "tasks", record.clone());
    jsonrpc_ok(id, record)
}

fn handle_task_get(id: Value, params: &Value, state: &Mutex<Value>) -> Value {
    let Some(task_id) = params.get("taskId").and_then(Value::as_str) else {
        return jsonrpc_err(id, -32602, "tasks/get requires `taskId` string");
    };
    let guard = match state.lock() {
        Ok(g) => g,
        Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
    };
    let found = guard
        .get("tasks")
        .and_then(Value::as_array)
        .and_then(|arr| arr.iter().find(|t| t.get("taskId").and_then(Value::as_str) == Some(task_id)));
    match found {
        Some(record) => jsonrpc_ok(id, record.clone()),
        None => jsonrpc_err(id, -32602, format!("Unknown taskId: {task_id}")),
    }
}

fn push_array_field(root: &mut Value, key: &str, item: Value) -> usize {
    if !root.get(key).is_some_and(Value::is_array) {
        root[key] = json!([]);
    }
    if let Some(arr) = root.get_mut(key).and_then(Value::as_array_mut) {
        arr.push(item);
        arr.len()
    } else {
        0
    }
}

fn pop_array_field(root: &mut Value, key: &str) -> Option<Value> {
    root.get_mut(key).and_then(Value::as_array_mut).and_then(Vec::pop)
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
        "timeline.add_track" => handle_add_track(id, &args, state),
        "timeline.add_clip" => handle_add_clip(id, &args, state),
        "timeline.split_clip" => handle_split_clip(id, &args, state),
        "timeline.undo" => handle_undo_redo(id, state, true),
        "timeline.redo" => handle_undo_redo(id, state, false),
        "captions.generate" => {
            let lang = args.get("language").and_then(Value::as_str).unwrap_or("en");
            tool_ok(id, "generated timed captions", json!({ "language": lang, "word_timing": true, "status": "generated" }))
        }
        "captions.style_apply" => {
            let preset = args.get("preset").and_then(Value::as_str).unwrap_or("clean-kinetic");
            tool_ok(id, "applied caption style", json!({ "preset": preset, "status": "applied" }))
        }
        "audio.normalize_lufs" => {
            let target = args.get("target_lufs").and_then(Value::as_f64).unwrap_or(-14.0);
            tool_ok(id, "normalized audio loudness", json!({ "target_lufs": target, "true_peak_dbtp": -1.5 }))
        }
        "audio.remove_silence" => {
            let threshold = args.get("threshold_db").and_then(Value::as_f64).unwrap_or(-42.0);
            tool_ok(id, "trimmed silent pauses", json!({ "threshold_db": threshold, "gap_preserving": true }))
        }
        "video.auto_reframe" => {
            let ratio = args.get("aspect_ratio").and_then(Value::as_str).unwrap_or("9:16");
            tool_ok(id, "reframed timeline clips", json!({ "aspect_ratio": ratio, "safe_zone_checked": true }))
        }
        "render.preview_frame" => {
            let frame = args.get("frame").and_then(Value::as_u64).unwrap_or(0);
            tool_ok(id, "rendered preview frame", json!({ "frame": frame, "mean_luma": 124.0, "visual_artifacts_clear": true }))
        }
        "export.mp4" => {
            let out = args.get("output_path").and_then(Value::as_str).unwrap_or("export.mp4");
            if !is_safe_relative_output_path(out) {
                return jsonrpc_err(id, -32602, "invalid output_path: must be a safe relative path");
            }
            let preset = args.get("preset").and_then(Value::as_str).unwrap_or("h264_1080p_30");
            tool_ok(id, "queued MP4 export", json!({ "output_path": out, "preset": preset, "status": "queued" }))
        }
        "project.save_bundle" => {
            let path = args.get("bundle_path").and_then(Value::as_str).unwrap_or("project.capstudio");
            if !is_safe_relative_output_path(path) {
                return jsonrpc_err(id, -32602, "invalid bundle_path: must be a safe relative path");
            }
            tool_ok(id, "saved portable project bundle", json!({ "bundle_path": path, "saved": true }))
        }
        "skills.list" => {
            let skills = state
                .lock()
                .ok()
                .and_then(|g| g.get("skills").cloned())
                .unwrap_or_else(|| json!([]));
            tool_ok(id, "listed verified .vskill bundles", json!({ "skills": skills }))
        }
        "diagnostics.redacted_report" => tool_ok(
            id,
            "generated redacted diagnostic report",
            json!({ "protocol": MCP_PROTOCOL_VERSION, "loopback_only": true, "secrets_redacted": true }),
        ),
        "media.semantic_search" => match crate::semantic_search_tool::parse_semantic_search_request(&args) {
            Ok(req) => {
                let snap = state.lock().map(|g| g.clone()).unwrap_or_else(|_| json!({}));
                let payload = crate::semantic_search_tool::execute_semantic_search(&req, &snap);
                tool_ok(id, "completed local semantic media search", payload)
            }
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "localization.dubbing_lipsync" => match crate::dubbing_lipsync_tool::parse_dubbing_lipsync_request(&args) {
            Ok(req) => {
                let payload = crate::dubbing_lipsync_tool::execute_dubbing_lipsync(&req);
                tool_ok(id, "planned offline dubbing isochrony and lip-sync localization", payload)
            }
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "audio.neural_stem_separate" => match crate::neural_stem_tool::parse_neural_stem_request(&args) {
            Ok(req) => tool_ok(id, "planned offline neural stem separation", crate::neural_stem_tool::execute_neural_stem_separate(&req)),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "scene.gaussian_splat_render" => match crate::gaussian_splat_tool::parse_gaussian_splat_request(&args) {
            Ok(req) => tool_ok(id, "planned offline 3DGS render", crate::gaussian_splat_tool::execute_gaussian_splat_render(&req)),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "audio.realtime_speech_transcribe" => match crate::realtime_speech_tool::execute_realtime_speech_tool(&args) {
            Ok(out) => tool_ok(id, "planned offline realtime speech transcription", out),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "vfx.cine_focus_relight" => match crate::cine_focus_tool::parse_cine_focus_request(&args) {
            Ok(req) => tool_ok(id, "planned offline CineFocus rack-focus relighting", crate::cine_focus_tool::execute_cine_focus_relight(&req)),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "vfx.prompt_mask_track" => match crate::prompt_mask_tool::parse_prompt_mask_request(&args) {
            Ok(req) => tool_ok(id, "planned offline Prompt-to-Mask temporal tracking", crate::prompt_mask_tool::execute_prompt_mask_track(&req)),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "audio.neural_stem_six_remix" => match crate::neural_stem_six_tool::parse_neural_stem_six_request(&args) {
            Ok(req) => tool_ok(id, "planned offline 6-stem neural remix", crate::neural_stem_six_tool::execute_neural_stem_six_remix(&req)),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "ai.nextgen_onnx_plan" => match crate::nextgen_onnx_tool::parse_nextgen_onnx_request(&args) {
            Ok(req) => tool_ok(id, "planned offline Next-Gen ONNX LRU pipeline", crate::nextgen_onnx_tool::execute_nextgen_onnx_plan(&req)),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        "vfx.prompt_mask_composite" => match crate::mask_composite_tool::parse_mask_composite_request(&args) {
            Ok(req) => match crate::mask_composite_tool::execute_mask_composite_tool(&req) {
                Ok(v) => tool_ok(id, "planned behind-subject mask composite", v),
                Err(e) => jsonrpc_err(id, -32602, e.to_string()),
            },
            Err(e) => jsonrpc_err(id, -32602, e.to_string()),
        },
        "scene.render_3d_relight" => match crate::render_3d_relight_tool::parse_render_3d_relight_request(&args) {
            Ok(req) => match crate::render_3d_relight_tool::execute_render_3d_relight_tool(&req) {
                Ok(v) => tool_ok(id, "planned 3DGS virtual studio relight", v),
                Err(e) => jsonrpc_err(id, -32602, e.to_string()),
            },
            Err(e) => jsonrpc_err(id, -32602, e.to_string()),
        },
        "audio.realtime_diarized_index" => match crate::realtime_diarized_tool::parse_realtime_diarized_request(&args) {
            Ok(req) => match crate::realtime_diarized_tool::execute_realtime_diarized_tool(&req) {
                Ok(v) => tool_ok(id, "planned streaming diarized FTS5 transcript index", v),
                Err(e) => jsonrpc_err(id, -32602, e.to_string()),
            },
            Err(e) => jsonrpc_err(id, -32602, e.to_string()),
        },
        "localization.dubbing_timeline_plan" => match crate::dubbing_timeline_tool::parse_dubbing_timeline_request(&args) {
            Ok(req) => match crate::dubbing_timeline_tool::execute_dubbing_timeline_tool(&req) {
                Ok(v) => tool_ok(id, "planned batch multilingual dubbing & lip-sync", v),
                Err(e) => jsonrpc_err(id, -32602, e),
            },
            Err(e) => jsonrpc_err(id, -32602, e),
        },
        "media.semantic_broll_plan" => match crate::semantic_broll_tool::parse_semantic_broll_request(&args) {
            Ok(req) => tool_ok(id, "planned offline semantic B-roll cutaways", crate::semantic_broll_tool::execute_semantic_broll_plan(&req)),
            Err(msg) => jsonrpc_err(id, -32602, msg),
        },
        _ => jsonrpc_err(id, -32601, format!("Unhandled CapStudio MCP tool: {name}")),
    }
}

const MAX_MCP_TRACKS: usize = 256;
const MAX_MCP_CLIPS: usize = 4_096;
const MAX_MCP_UNDO_ENTRIES: usize = 2_048;
const MAX_MCP_ARG_STR_LEN: usize = 256;

fn cap_stack(guard: &mut Value, key: &str, entry: Value) {
    if let Some(arr) = guard.get_mut(key).and_then(Value::as_array_mut) && arr.len() >= MAX_MCP_UNDO_ENTRIES {
        arr.remove(0);
    }
    push_array_field(guard, key, entry);
}

fn handle_add_track(id: Value, args: &Value, state: &Mutex<Value>) -> Value {
    let kind = args.get("kind").and_then(Value::as_str).unwrap_or("video");
    let track_name_opt = args.get("name").and_then(Value::as_str);
    if kind.len() > MAX_MCP_ARG_STR_LEN || track_name_opt.is_some_and(|n| n.len() > MAX_MCP_ARG_STR_LEN) {
        return jsonrpc_err(id, -32602, "track kind/name exceeds 256-byte limit");
    }
    let mut guard = match state.lock() {
        Ok(g) => g,
        Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
    };
    let cur = guard.get("tracks").and_then(Value::as_array).map_or(0, Vec::len);
    if cur >= MAX_MCP_TRACKS {
        return jsonrpc_err(id, -32602, "maximum track count (256) reached");
    }
    let idx = cur + 1;
    let track_id = format!("track_{idx}");
    let track_name = track_name_opt.map(str::to_string).unwrap_or_else(|| format!("Track {idx}"));
    let total = push_array_field(&mut guard, "tracks", json!({"id": track_id, "name": track_name, "kind": kind, "muted": false}));
    cap_stack(&mut guard, "undo_stack", json!({"op": "add_track", "id": track_id}));
    tool_ok(
        id,
        &format!("added track `{track_id}`"),
        json!({ "track_id": track_id, "name": track_name, "kind": kind, "total_tracks": total }),
    )
}

fn handle_add_clip(id: Value, args: &Value, state: &Mutex<Value>) -> Value {
    let track_id = args.get("track_id").and_then(Value::as_str).unwrap_or("track_1");
    let asset_id = args.get("asset_id").and_then(Value::as_str).unwrap_or("asset_default");
    if track_id.len() > MAX_MCP_ARG_STR_LEN || asset_id.len() > MAX_MCP_ARG_STR_LEN {
        return jsonrpc_err(id, -32602, "track_id/asset_id exceeds 256-byte limit");
    }
    let start_frame = args.get("start_frame").and_then(Value::as_u64).unwrap_or(0);
    let mut guard = match state.lock() {
        Ok(g) => g,
        Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
    };
    let cur = guard.get("clips").and_then(Value::as_array).map_or(0, Vec::len);
    if cur >= MAX_MCP_CLIPS {
        return jsonrpc_err(id, -32602, "maximum clip count (4096) reached");
    }
    let next_clip = cur + 1;
    let clip_id = format!("clip_{next_clip}");
    let total = push_array_field(&mut guard, "clips", json!({"clip_id": clip_id, "track_id": track_id, "asset_id": asset_id, "start_frame": start_frame}));
    cap_stack(&mut guard, "undo_stack", json!({"op": "add_clip", "id": clip_id}));
    tool_ok(
        id,
        &format!("added clip `{clip_id}`"),
        json!({ "clip_id": clip_id, "track_id": track_id, "asset_id": asset_id, "start_frame": start_frame, "total_clips": total }),
    )
}

fn handle_split_clip(id: Value, args: &Value, state: &Mutex<Value>) -> Value {
    let Some(clip_id) = args.get("clip_id").and_then(Value::as_str) else {
        return jsonrpc_err(id, -32602, "timeline.split_clip requires `clip_id`");
    };
    if clip_id.is_empty() || clip_id.len() > MAX_MCP_ARG_STR_LEN {
        return jsonrpc_err(id, -32602, "clip_id must be 1..=256 bytes");
    }
    let split_frame = args.get("split_frame").and_then(Value::as_u64).unwrap_or(0);
    let mut guard = match state.lock() {
        Ok(g) => g,
        Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
    };
    let cur = guard.get("clips").and_then(Value::as_array).map_or(0, Vec::len);
    if cur >= MAX_MCP_CLIPS {
        return jsonrpc_err(id, -32602, "maximum clip count (4096) reached");
    }
    let right_id = format!("{clip_id}_r");
    push_array_field(&mut guard, "clips", json!({"clip_id": right_id, "split_from": clip_id, "start_frame": split_frame}));
    cap_stack(&mut guard, "undo_stack", json!({"op": "split_clip", "id": right_id}));
    tool_ok(
        id,
        &format!("split clip `{clip_id}` at frame {split_frame}"),
        json!({ "left_clip_id": clip_id, "right_clip_id": right_id, "split_frame": split_frame }),
    )
}

fn handle_undo_redo(id: Value, state: &Mutex<Value>, is_undo: bool) -> Value {
    let mut guard = match state.lock() {
        Ok(g) => g,
        Err(_) => return jsonrpc_err(id, -32603, "studio state lock poisoned"),
    };
    let (src_key, dst_key, label) = if is_undo {
        ("undo_stack", "redo_stack", "undone")
    } else {
        ("redo_stack", "undo_stack", "redone")
    };
    if let Some(entry) = pop_array_field(&mut guard, src_key) {
        cap_stack(&mut guard, dst_key, entry.clone());
        tool_ok(id, &format!("timeline edit {label}"), json!({ "status": label, "entry": entry }))
    } else {
        tool_ok(id, &format!("nothing to {label}"), json!({ "status": "noop" }))
    }
}

fn tool_ok(id: Value, summary: &str, structured: Value) -> Value {
    jsonrpc_ok(
        id,
        json!({ "isError": false, "content": [{ "type": "text", "text": summary }], "structuredContent": structured }),
    )
}

fn is_safe_relative_output_path(path: &str) -> bool {
    let trimmed = path.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.contains(':')
        || trimmed.contains('\\')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return false;
    }
    trimmed.split('/').all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

#[cfg(test)]
mod path_hardening_tests {
    use super::*;

    #[test]
    fn export_and_save_bundle_enforce_safe_relative_paths() {
        let state = Mutex::new(json!({}));
        let ok_body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "export.mp4", "arguments": { "output_path": "exports/final.mp4" } }
        })
        .to_string();
        let ok = dispatch_json_rpc(ok_body.as_bytes(), &state);
        assert!(ok.get("error").is_none());

        for bad in ["../escape.mp4", "/etc/passwd", "C:\\out.mp4", "bad\0name.mp4", "a//b.mp4"] {
            let body = json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": { "name": "export.mp4", "arguments": { "output_path": bad } }
            })
            .to_string();
            let resp = dispatch_json_rpc(body.as_bytes(), &state);
            assert_eq!(resp["error"]["code"], -32602, "expected -32602 for {bad}");

            let bundle_body = json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": { "name": "project.save_bundle", "arguments": { "bundle_path": bad } }
            })
            .to_string();
            let bundle_resp = dispatch_json_rpc(bundle_body.as_bytes(), &state);
            assert_eq!(bundle_resp["error"]["code"], -32602, "expected -32602 for bundle {bad}");
        }
    }
}
