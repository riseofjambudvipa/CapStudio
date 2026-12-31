// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Positive and negative E2E tests for the 26th localhost MCP tool `ai.nextgen_onnx_plan`.

use capstudio_mcp::{
    capstudio_mcp_tools, execute_nextgen_onnx_plan, parse_nextgen_onnx_request,
    validate_nextgen_onnx_mcp_stage,
};
use serde_json::json;

#[test]
fn registry_contains_26th_tool_nextgen_onnx_plan() {
    let tools = capstudio_mcp_tools();
    assert!(tools.len() >= 26);
    assert!(
        tools.iter().any(|t| t.name == "ai.nextgen_onnx_plan"),
        "ai.nextgen_onnx_plan must be registered"
    );
}

#[test]
fn positive_sequential_lru_plan_and_zero_lsb_bypass() {
    let req = parse_nextgen_onnx_request(&json!({
        "pipeline_id": "creator_reel_2027",
        "ram_ceiling_mib": 128,
        "emit_patch": true
    }))
    .expect("default 3-stage vision pipeline should pass");
    let out = execute_nextgen_onnx_plan(&req);
    assert_eq!(out["within_mobile_ram_cap"], json!(true));
    assert_eq!(out["stage_count"], json!(3));
    assert_eq!(out["total_evictions"], json!(2));
    assert_eq!(out["zero_lsb_bypass"], json!(false));
    assert_eq!(
        out["dry_run_patch"][0]["path"],
        json!("/onnx_pipelines/creator_reel_2027")
    );

    let bypass_req = parse_nextgen_onnx_request(&json!({
        "pipeline_id": "bypass_pipe",
        "bypass": true
    }))
    .expect("bypass request should pass");
    let bypass_out = execute_nextgen_onnx_plan(&bypass_req);
    assert_eq!(bypass_out["zero_lsb_bypass"], json!(true));
    assert_eq!(bypass_out["peak_ram_mib"], json!(0));
    assert_eq!(bypass_out["dry_run_patch"], json!([]));
}

#[test]
fn negative_firewall_pointer_injection_and_ram_overflow_fail_closed() {
    assert!(validate_nextgen_onnx_mcp_stage("mobileclip-s2", "Apache-2.0").is_err());
    assert!(validate_nextgen_onnx_mcp_stage("edgesam-3x", "Apache-2.0").is_err());
    assert!(validate_nextgen_onnx_mcp_stage("mmaudio-v2", "MIT").is_err());
    assert!(validate_nextgen_onnx_mcp_stage("unknown-model-x", "Apache-2.0").is_err());

    assert!(parse_nextgen_onnx_request(&json!({"pipeline_id": "../bad~1"})).is_err());
    assert!(
        parse_nextgen_onnx_request(&json!({"pipeline_id": "ok", "ram_ceiling_mib": 256})).is_err()
    );
}
