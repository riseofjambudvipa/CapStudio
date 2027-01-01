// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread;

use capstudio_mcp::http_server::{
    LocalMcpHttpServer, MAX_MCP_HTTP_BODY_BYTES, capstudio_mcp_tools,
};
use capstudio_mcp::MCP_PROTOCOL_VERSION;
use serde_json::{Value, json};

const TEST_SESSION_ID: &str = "capstudio-live-session-e2e-2026";

fn send_raw_http(addr: SocketAddr, raw_request: &str) -> (u16, String, Value) {
    let mut stream = TcpStream::connect(addr).expect("connect to loopback MCP server");
    stream
        .write_all(raw_request.as_bytes())
        .expect("write HTTP request");
    stream.flush().expect("flush HTTP request");

    let mut raw_resp = String::new();
    stream
        .read_to_string(&mut raw_resp)
        .expect("read HTTP response");

    let (head, body) = raw_resp
        .split_once("\r\n\r\n")
        .expect("HTTP response should contain header/body delimiter");
    let status_line = head.lines().next().expect("HTTP status line");
    let status_code: u16 = status_line
        .split_whitespace()
        .nth(1)
        .expect("HTTP status code")
        .parse()
        .expect("numeric status code");
    let json_body: Value = serde_json::from_str(body).expect("JSON response body");
    (status_code, head.to_string(), json_body)
}

fn post_jsonrpc(addr: SocketAddr, payload: &Value) -> (u16, String, Value) {
    let body = payload.to_string();
    let req = format!(
        "POST /mcp HTTP/1.1\r\n\
         Host: 127.0.0.1:{}\r\n\
         Origin: http://localhost:{}\r\n\
         Mcp-Session-Id: {TEST_SESSION_ID}\r\n\
         MCP-Protocol-Version: {MCP_PROTOCOL_VERSION}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\
         \r\n\
         {body}",
        addr.port(),
        addr.port(),
        body.len()
    );
    send_raw_http(addr, &req)
}

#[test]
fn live_tcp_initialize_tools_list_and_tools_call_succeed() {
    let server =
        LocalMcpHttpServer::bind_loopback(0, TEST_SESSION_ID.to_string()).expect("bind loopback");
    assert!(server.local_addr().ip().is_loopback());
    let handle = server.spawn().expect("spawn live MCP server");
    let addr = handle.local_addr();

    // 1. Live JSON-RPC 2.0 `initialize`
    let (status, headers, init_resp) = post_jsonrpc(
        addr,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        }),
    );
    assert_eq!(status, 200);
    assert!(headers.contains(&format!("Mcp-Session-Id: {TEST_SESSION_ID}")));
    assert_eq!(init_resp["jsonrpc"], "2.0");
    assert_eq!(init_resp["id"], 1);
    assert_eq!(init_resp["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);
    assert_eq!(init_resp["result"]["serverInfo"]["name"], "capstudio-mcp");

    // 2. Live JSON-RPC 2.0 `tools/list` asserts all 16 CapStudio tools
    let (status, _, list_resp) = post_jsonrpc(
        addr,
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        }),
    );
    assert_eq!(status, 200);
    let tools = list_resp["result"]["tools"]
        .as_array()
        .expect("tools array");
    assert_eq!(tools.len(), 28);
    assert_eq!(capstudio_mcp_tools().len(), 28);
    let names: Vec<&str> = tools
        .iter()
        .map(|t| t["name"].as_str().expect("tool name"))
        .collect();
    for expected in [
        "timeline.add_track",
        "timeline.add_clip",
        "timeline.split_clip",
        "timeline.undo",
        "timeline.redo",
        "captions.generate",
        "captions.style_apply",
        "audio.normalize_lufs",
        "audio.remove_silence",
        "video.auto_reframe",
        "render.preview_frame",
        "export.mp4",
        "project.save_bundle",
        "ai.dry_run_patch",
        "skills.list",
        "diagnostics.redacted_report",
    ] {
        assert!(names.contains(&expected), "missing MCP tool `{expected}`");
    }

    // 3. Live JSON-RPC 2.0 `tools/call` -> `timeline.add_track`
    let (status, _, track_resp) = post_jsonrpc(
        addr,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "timeline.add_track",
                "arguments": { "name": "Main Video", "kind": "video" }
            }
        }),
    );
    assert_eq!(status, 200);
    assert_eq!(track_resp["result"]["isError"], false);
    assert_eq!(
        track_resp["result"]["structuredContent"]["track_id"],
        "track_1"
    );
    assert_eq!(track_resp["result"]["structuredContent"]["total_tracks"], 1);

    // 4. Live JSON-RPC 2.0 `tools/call` -> `ai.dry_run_patch`
    let (status, _, dry_run_resp) = post_jsonrpc(
        addr,
        &json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "ai.dry_run_patch",
                "arguments": {
                    "patch": [
                        { "op": "test", "path": "/fps", "value": 30 },
                        { "op": "replace", "path": "/fps", "value": 60 }
                    ]
                }
            }
        }),
    );
    assert_eq!(status, 200);
    assert_eq!(dry_run_resp["result"]["isError"], false);
    let preview = &dry_run_resp["result"]["structuredContent"];
    assert_eq!(preview["has_changes"], true);
    assert_eq!(preview["before"]["fps"], 30);
    assert_eq!(preview["after"]["fps"], 60);
    assert_eq!(preview["touched_paths"], json!(["/fps"]));

    handle.stop();
}

#[test]
fn live_tcp_blocks_dns_rebinding_csrf_get_missing_session_oversize_and_unknown_method() {
    let server =
        LocalMcpHttpServer::bind_loopback(0, TEST_SESSION_ID.to_string()).expect("bind loopback");
    let handle = server.spawn().expect("spawn live MCP server");
    let addr = handle.local_addr();
    let port = addr.port();
    let init_body = json!({"jsonrpc": "2.0", "id": 10, "method": "initialize"}).to_string();

    // 1. DNS-rebinding attack (`Host: evil.attacker.com`) -> 403 Forbidden
    let dns_rebind_req = format!(
        "POST /mcp HTTP/1.1\r\n\
         Host: evil.attacker.com\r\n\
         Mcp-Session-Id: {TEST_SESSION_ID}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{init_body}",
        init_body.len()
    );
    let (status, _, body) = send_raw_http(addr, &dns_rebind_req);
    assert_eq!(status, 403);
    assert!(body["error"].as_str().unwrap_or_default().contains("Host"));

    // 2. Cross-origin attack (`Origin: https://evil.example`) -> 403 Forbidden
    let csrf_req = format!(
        "POST /mcp HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Origin: https://evil.example\r\n\
         Mcp-Session-Id: {TEST_SESSION_ID}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{init_body}",
        init_body.len()
    );
    let (status, _, body) = send_raw_http(addr, &csrf_req);
    assert_eq!(status, 403);
    assert!(body["error"].as_str().unwrap_or_default().contains("Origin"));

    // 3. Wrong HTTP method (`GET`) -> 405 Method Not Allowed
    let get_req = format!(
        "GET /mcp HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Mcp-Session-Id: {TEST_SESSION_ID}\r\n\r\n"
    );
    let (status, _, _) = send_raw_http(addr, &get_req);
    assert_eq!(status, 405);

    // 4. Missing `Mcp-Session-Id` -> 403 Forbidden
    let missing_session_req = format!(
        "POST /mcp HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{init_body}",
        init_body.len()
    );
    let (status, _, body) = send_raw_http(addr, &missing_session_req);
    assert_eq!(status, 403);
    assert!(
        body["error"]
            .as_str()
            .unwrap_or_default()
            .contains("Mcp-Session-Id")
    );

    // 5. Oversized Content-Length (> 1 MiB) -> 413 Payload Too Large
    let oversize_req = format!(
        "POST /mcp HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Mcp-Session-Id: {TEST_SESSION_ID}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n",
        MAX_MCP_HTTP_BODY_BYTES + 1
    );
    let (status, _, _) = send_raw_http(addr, &oversize_req);
    assert_eq!(status, 413);

    // 6. Unknown JSON-RPC method -> 200 OK with JSON-RPC error code -32601
    let (status, _, rpc_err) = post_jsonrpc(
        addr,
        &json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "studio/unknown_method",
            "params": {}
        }),
    );
    assert_eq!(status, 200);
    assert_eq!(rpc_err["id"], 99);
    assert_eq!(rpc_err["error"]["code"], -32601);

    handle.stop();
}

#[test]
fn serve_one_handles_single_deterministic_tcp_request() {
    let server =
        LocalMcpHttpServer::bind_loopback(0, TEST_SESSION_ID.to_string()).expect("bind loopback");
    let addr = server.local_addr();
    let client = thread::spawn(move || {
        post_jsonrpc(
            addr,
            &json!({
                "jsonrpc": "2.0",
                "id": 7,
                "method": "tools/call",
                "params": { "name": "diagnostics.redacted_report", "arguments": {} }
            }),
        )
    });

    server.serve_one().expect("serve single deterministic request");
    let (status, _, resp) = client.join().expect("client thread");
    assert_eq!(status, 200);
    assert_eq!(resp["result"]["structuredContent"]["loopback_only"], true);
    assert_eq!(
        resp["result"]["structuredContent"]["secrets_redacted"],
        true
    );
}
