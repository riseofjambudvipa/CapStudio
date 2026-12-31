// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpStream;

use capstudio_mcp::{
    LocalMcpHttpServer, MCP_PROTOCOL_VERSION, capstudio_mcp_tools, execute_gaussian_splat_render,
    parse_gaussian_splat_request, validate_gaussian_splat_mcp_firewall,
};
use serde_json::{Value, json};

#[test]
fn gaussian_splat_mcp_firewall_blocks_inria_gpl_and_nc_and_permits_apache2_gsplat() {
    assert_eq!(
        validate_gaussian_splat_mcp_firewall("gsplat-webgpu-v1", "Apache-2.0"),
        Ok("Apache-2.0")
    );
    assert!(validate_gaussian_splat_mcp_firewall("inria-3dgs", "Apache-2.0").is_err());
    assert!(validate_gaussian_splat_mcp_firewall("graphdeco-3dgs", "MIT").is_err());
    assert!(validate_gaussian_splat_mcp_firewall("gsplat-gpl", "Apache-2.0").is_err());
    assert!(validate_gaussian_splat_mcp_firewall("gsplat-webgpu-v1", "CC-BY-NC-4.0").is_err());

    let req = parse_gaussian_splat_request(&json!({
        "scene_id": "studio_stage_01",
        "splat_count": 1024,
        "frame_count": 24,
        "bypass": true
    }))
    .expect("valid bypass request");
    let out = execute_gaussian_splat_render(&req);
    assert_eq!(out["bypass_zero_lsb"], true);
    assert_eq!(out["bitonic_passes"], 0);
    assert_eq!(out["meets_100fps_target"], true);
    assert_eq!(out["within_mobile_vram_cap"], true);
    assert_eq!(out["dry_run_patch"].as_array().map(Vec::len), Some(1));
}

#[test]
fn gaussian_splat_mcp_tool_registers_as_20th_tool_and_dispatches_over_loopback() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 26);
    assert!(tools.iter().any(|t| t.name == "scene.gaussian_splat_render"));

    let server = LocalMcpHttpServer::bind_loopback(0, "capstudio_3dgs_e2e_session_01".to_string())
        .expect("bind loopback");
    let addr = server.local_addr();
    let session_id = server.session_id().to_string();
    let handle = server.spawn().expect("spawn mcp");

    let body = json!({
        "jsonrpc": "2.0",
        "id": 20,
        "method": "tools/call",
        "params": {
            "name": "scene.gaussian_splat_render",
            "arguments": {
                "scene_id": "virtual_set_a",
                "splat_count": 512,
                "frame_count": 30
            }
        }
    })
    .to_string();

    let raw_req = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: http://localhost:{}\r\nMCP-Protocol-Version: {}\r\nMcp-Session-Id: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        addr.port(),
        addr.port(),
        MCP_PROTOCOL_VERSION,
        session_id,
        body.len(),
        body
    );

    let mut stream = TcpStream::connect(addr).expect("connect");
    stream.write_all(raw_req.as_bytes()).expect("write");
    let mut resp = String::new();
    stream.read_to_string(&mut resp).expect("read");
    drop(handle);

    let json_part = resp.split("\r\n\r\n").nth(1).expect("http body");
    let parsed: Value = serde_json::from_str(json_part).expect("jsonrpc response");
    assert_eq!(parsed["result"]["structuredContent"]["tool"], "scene.gaussian_splat_render");
    assert_eq!(parsed["result"]["structuredContent"]["spdx_license"], "Apache-2.0");
    assert_eq!(parsed["result"]["structuredContent"]["meets_100fps_target"], true);
}
