// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpStream;

use capstudio_mcp::{
    LocalMcpHttpServer, MCP_PROTOCOL_VERSION, capstudio_mcp_tools, execute_cine_focus_relight,
    parse_cine_focus_request, validate_cine_focus_mcp_firewall,
};
use serde_json::{Value, json};

#[test]
fn cine_focus_tool_is_registered_as_22nd_tool_and_plans_dry_run_patch() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 25);
    assert!(tools.iter().any(|t| t.name == "vfx.cine_focus_relight"));

    let req = parse_cine_focus_request(&json!({
        "clip_id": "clip_hero_01",
        "model_id": "video-depth-anything-small-int8",
        "license": "Apache-2.0",
        "width": 1920,
        "height": 1080,
        "frame_count": 16,
        "start_focus_depth": 0.20,
        "end_focus_depth": 0.85,
        "aperture_fstop": 1.8,
        "light_azimuth_deg": 60.0,
        "relight_intensity": 0.65,
        "emit_patch": true
    }))
    .expect("valid Apache-2.0 CineFocus MCP request");

    let out = execute_cine_focus_relight(&req);
    assert_eq!(out["tool"], "vfx.cine_focus_relight");
    assert_eq!(out["status"], "planned");
    assert_eq!(out["vram_within_mobile_cap"], true);
    assert_eq!(out["zero_lsb_bypass"], false);
    assert!(out["dry_run_patch"].is_object());
}

#[test]
fn cine_focus_tool_blocks_noncommercial_models_homoglyphs_and_excess_vram() {
    assert!(validate_cine_focus_mcp_firewall("depth-anything-v2-large", "Apache-2.0").is_err());
    assert!(validate_cine_focus_mcp_firewall("video-depth-anything-small-int8", "CC-BY-NC-4.0").is_err());
    assert!(validate_cine_focus_mcp_firewall("video-depth-anything-small-int8", "GPL-3.0").is_err());
    assert!(validate_cine_focus_mcp_firewall("vid\u{0435}o-depth-anything-small", "Apache-2.0").is_err());

    assert!(parse_cine_focus_request(&json!({
        "clip_id": "clip_4k",
        "model_id": "video-depth-anything-small-int8",
        "license": "Apache-2.0",
        "width": 4096,
        "height": 4096
    })).is_err());
}

#[test]
fn localhost_mcp_server_dispatches_vfx_cine_focus_relight_over_loopback() {
    let server = LocalMcpHttpServer::bind_loopback(0, "capstudio_cine_focus_e2e_01".to_owned())
        .expect("bind loopback");
    let addr = server.local_addr();
    let session_id = server.session_id().to_owned();
    let handle = server.spawn().expect("spawn mcp");

    let payload = json!({
        "jsonrpc": "2.0",
        "id": 22,
        "method": "tools/call",
        "params": {
            "name": "vfx.cine_focus_relight",
            "arguments": {
                "clip_id": "clip_a_roll",
                "model_id": "depth-anything-v2-small-int8",
                "license": "Apache-2.0",
                "bypass": true
            }
        }
    })
    .to_string();

    let mut stream = TcpStream::connect(addr).expect("connect");
    let req = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: http://localhost:{}\r\nMCP-Protocol-Version: {}\r\nMcp-Session-Id: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        addr.port(),
        addr.port(),
        MCP_PROTOCOL_VERSION,
        session_id,
        payload.len(),
        payload
    );
    stream.write_all(req.as_bytes()).expect("write");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("read");
    drop(handle);

    let body = raw.split("\r\n\r\n").nth(1).expect("http body");
    let resp: Value = serde_json::from_str(body).expect("json");
    let structured = &resp["result"]["structuredContent"];
    assert_eq!(structured["tool"], "vfx.cine_focus_relight");
    assert_eq!(structured["status"], "planned");
    assert_eq!(structured["zero_lsb_bypass"], true);
}
