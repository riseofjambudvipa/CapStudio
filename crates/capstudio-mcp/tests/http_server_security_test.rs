// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpStream;

use capstudio_mcp::{LocalMcpHttpServer, LocalhostMcpGuard, MAX_MCP_HTTP_BODY_BYTES};

#[test]
fn mcp_guard_rejects_crlf_in_session_id() {
    assert!(LocalhostMcpGuard::new(43120, "valid-session-123".to_string(), MAX_MCP_HTTP_BODY_BYTES).is_ok());
    assert!(LocalhostMcpGuard::new(43120, "evil\r\nX-Injected: 1".to_string(), MAX_MCP_HTTP_BODY_BYTES).is_err());
    assert!(LocalhostMcpGuard::new(43120, "evil\nline".to_string(), MAX_MCP_HTTP_BODY_BYTES).is_err());
}

#[test]
fn mcp_server_blocks_oversized_single_line_and_duplicate_headers() {
    let server = LocalMcpHttpServer::bind_loopback(0, "sec-session-01".to_string())
        .expect("bind loopback");
    let addr = server.local_addr();
    let handle = server.spawn().expect("spawn server");

    // 1. Negative: oversized single line without newline (>16 KiB) must be rejected without OOM.
    {
        let mut client = TcpStream::connect(addr).expect("connect");
        let huge_line = "A".repeat(20 * 1024);
        let _ = client.write_all(huge_line.as_bytes());
        let _ = client.flush();
        let mut resp = String::new();
        let _ = client.read_to_string(&mut resp);
        assert!(resp.starts_with("HTTP/1.1 400"), "expected 400, got: {resp}");
    }

    // 2. Negative: duplicate Content-Length header smuggling must be rejected.
    {
        let mut client = TcpStream::connect(addr).expect("connect");
        let req = format!(
            "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nContent-Length: 2\r\nMcp-Session-Id: sec-session-01\r\n\r\n{{}}"
        );
        client.write_all(req.as_bytes()).expect("write dup req");
        let mut resp = String::new();
        client.read_to_string(&mut resp).expect("read dup resp");
        assert!(resp.starts_with("HTTP/1.1 400"), "expected 400, got: {resp}");
        assert!(resp.contains("duplicate HTTP header"));
    }

    // 3. Negative: Transfer-Encoding header must be rejected.
    {
        let mut client = TcpStream::connect(addr).expect("connect");
        let req = format!(
            "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nMcp-Session-Id: sec-session-01\r\n\r\n0\r\n\r\n"
        );
        client.write_all(req.as_bytes()).expect("write te req");
        let mut resp = String::new();
        client.read_to_string(&mut resp).expect("read te resp");
        assert!(resp.starts_with("HTTP/1.1 400"), "expected 400, got: {resp}");
    }

    // 4. Positive: valid JSON-RPC request still succeeds with 200 OK.
    {
        let mut client = TcpStream::connect(addr).expect("connect");
        let body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#;
        let req = format!(
            "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nMcp-Session-Id: sec-session-01\r\n\r\n{body}",
            body.len()
        );
        client.write_all(req.as_bytes()).expect("write valid req");
        let mut resp = String::new();
        client.read_to_string(&mut resp).expect("read valid resp");
        assert!(resp.starts_with("HTTP/1.1 200 OK"), "expected 200 OK, got: {resp}");
    }

    handle.stop();
}
