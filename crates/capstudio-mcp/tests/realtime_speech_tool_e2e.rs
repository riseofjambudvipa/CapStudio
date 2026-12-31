// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpStream;

use capstudio_mcp::{
    LocalMcpHttpServer, MCP_PROTOCOL_VERSION, capstudio_mcp_tools, execute_realtime_speech_tool,
    validate_realtime_speech_mcp_firewall,
};
use serde_json::{Value, json};

#[test]
fn realtime_speech_mcp_firewall_blocks_noncommercial_and_permits_voxtral_and_whisper() {
    assert_eq!(
        validate_realtime_speech_mcp_firewall("voxtral-mini-4b-realtime-int8", "Apache-2.0"),
        Ok(("Apache-2.0", 40, 118))
    );
    assert_eq!(
        validate_realtime_speech_mcp_firewall("whisper-large-v3-turbo-int8", "MIT"),
        Ok(("MIT", 60, 108))
    );
    for (model_id, license) in [
        ("mmaudio-v2", "Apache-2.0"),
        ("voxtral_nc", "Apache-2.0"),
        ("voxtral-mini-4b-realtime-int8", "GPL-3.0"),
        ("voxtral-mini-4b-realtime-int8", "CC-BY-NC-4.0"),
    ] {
        assert!(
            validate_realtime_speech_mcp_firewall(model_id, license).is_err(),
            "must block {model_id} ({license})"
        );
    }

    // Positive: 0-LSB bypass emits 0 cues and empty patch.
    let bypassed = execute_realtime_speech_tool(&json!({
        "clip_id": "clip_silent",
        "bypass": true
    }))
    .expect("bypass");
    assert_eq!(bypassed["bypass_zero_lsb"], true);
    assert_eq!(bypassed["cue_count"], 0);
    assert_eq!(bypassed["dry_run_patch"].as_array().map(Vec::len), Some(0));

    // Negative: latency >= 200 ms rejected (Whisper 60ms lookahead + 145ms chunk = 205ms).
    assert!(
        execute_realtime_speech_tool(&json!({
            "clip_id": "clip_slow",
            "model_id": "whisper-large-v3-turbo-int8",
            "license": "MIT",
            "chunk_ms": 145
        }))
        .is_err()
    );
}

#[test]
fn realtime_speech_mcp_tool_registers_as_21st_tool_and_dispatches_over_loopback() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 25);
    assert!(tools.iter().any(|t| t.name == "audio.realtime_speech_transcribe"));

    let server = LocalMcpHttpServer::bind_loopback(0, "capstudio_speech_e2e_session_01".to_string())
        .expect("bind loopback");
    let addr = server.local_addr();
    let session_id = server.session_id().to_string();
    let handle = server.spawn().expect("spawn mcp");

    let payload = json!({
        "jsonrpc": "2.0",
        "id": 21,
        "method": "tools/call",
        "params": {
            "name": "audio.realtime_speech_transcribe",
            "arguments": {
                "clip_id": "interview_take_01",
                "chunk_ms": 80,
                "chunk_count": 12,
                "language_code": "hi",
                "format": "web_vtt"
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
    assert_eq!(structured["tool"], "audio.realtime_speech_transcribe");
    assert_eq!(structured["spdx_license"], "Apache-2.0");
    assert_eq!(structured["meets_sub200ms_target"], true);
    assert_eq!(structured["within_mobile_ram_cap"], true);
    assert_eq!(structured["bypass_zero_lsb"], false);
    assert_eq!(structured["dry_run_patch"].as_array().map(Vec::len), Some(1));
}
