// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for bounded atomic RFC 6902 patch execution.

use capstudio_mcp::{execute_atomic_tool_batch, AtomicToolBatchStep, McpError};
use serde_json::{json, Value};

fn make_step(tool_name: &str, ops: Value) -> AtomicToolBatchStep {
    AtomicToolBatchStep {
        tool_name: tool_name.to_string(),
        patch: serde_json::from_value(ops).expect("valid RFC 6902 patch"),
    }
}

#[test]
fn atomic_patch_accepts_valid_bounded_steps() {
    let mut state = json!({ "title": "Draft", "fps": 30 });
    let steps = vec![make_step(
        "timeline.set_fps",
        json!([
            { "op": "replace", "path": "/fps", "value": 60 },
            { "op": "replace", "path": "/title", "value": "Final" }
        ]),
    )];
    let report = execute_atomic_tool_batch(&mut state, &steps).expect("valid patch");
    assert_eq!(report.applied_steps, 1);
    assert_eq!(state["fps"], json!(60));
    assert_eq!(state["title"], json!("Final"));
}

#[test]
fn atomic_patch_rejects_excessive_steps_and_copy_amplification_without_mutating_state() {
    let mut state = json!({ "seed": "A".repeat(4_096) });
    let original = state.clone();

    // Negative 1: > 64 steps rejected cleanly.
    let too_many_steps: Vec<AtomicToolBatchStep> = (0..65)
        .map(|_| make_step("timeline.noop", json!([{ "op": "replace", "path": "/seed", "value": "B" }])))
        .collect();
    let err = execute_atomic_tool_batch(&mut state, &too_many_steps).unwrap_err();
    assert!(matches!(err, McpError::InvalidArgument(_)));
    assert_eq!(state, original);

    // Negative 2: RFC 6902 copy-amplification (> 2 MiB state growth) rejected & rolled back.
    let mut ops: Vec<Value> = Vec::new();
    ops.push(json!({ "op": "add", "path": "/a0", "value": "X".repeat(65_536) }));
    for i in 1..=10 {
        ops.push(json!({ "op": "add", "path": format!("/a{i}"), "value": [null, null] }));
        ops.push(json!({ "op": "copy", "from": format!("/a{}", i - 1), "path": format!("/a{i}/0") }));
        ops.push(json!({ "op": "copy", "from": format!("/a{}", i - 1), "path": format!("/a{i}/1") }));
    }
    let bomb = vec![make_step("timeline.patch", Value::Array(ops))];
    let bomb_err = execute_atomic_tool_batch(&mut state, &bomb).unwrap_err();
    assert!(matches!(bomb_err, McpError::DryRunPatchFailed(_)));
    assert_eq!(state, original, "state must roll back on copy-amplification DoS");
}
