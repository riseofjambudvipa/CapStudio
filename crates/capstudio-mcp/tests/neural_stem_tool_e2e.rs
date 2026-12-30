// SPDX-License-Identifier: Apache-2.0

//! End-to-end positive and negative tests for the 19th localhost MCP tool
//! `audio.neural_stem_separate` (HTDemucs MIT 4-stem/6-stem + Zero-GPL firewall).

use std::io::{Read, Write};
use std::net::TcpStream;

use capstudio_mcp::{
    LocalMcpHttpServer, MCP_PROTOCOL_VERSION, capstudio_mcp_tools, execute_neural_stem_separate,
    parse_neural_stem_request, validate_neural_stem_firewall,
};
use serde_json::{Value, json};

fn post_mcp(addr: std::net::SocketAddr, session_id: &str, body: &Value) -> Value {
    let payload = body.to_string();
    let req = format!(
        "POST /mcp HTTP/1.1\r\n\
         Host: 127.0.0.1:{}\r\n\
         Origin: http://127.0.0.1:{}\r\n\
         Content-Type: application/json\r\n\
         Mcp-Protocol-Version: {}\r\n\
         Mcp-Session-Id: {}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n{}",
        addr.port(),
        addr.port(),
        MCP_PROTOCOL_VERSION,
        session_id,
        payload.len(),
        payload
    );
    let mut stream = TcpStream::connect(addr).expect("connect loopback MCP");
    stream.write_all(req.as_bytes()).expect("write HTTP request");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("read HTTP response");
    let (_, body_part) = raw.split_once("\r\n\r\n").expect("HTTP header/body separator");
    serde_json::from_str(body_part).expect("JSON-RPC response")
}

#[test]
fn neural_stem_mcp_tool_registers_as_19th_tool_and_dispatches_over_loopback() {
    let tools = capstudio_mcp_tools();
    assert_eq!(tools.len(), 21);
    assert!(tools.iter().any(|t| t.name == "audio.neural_stem_separate"));

    let server = LocalMcpHttpServer::bind_loopback(0, "capstudio_stem_e2e_session_01".to_string())
        .expect("bind loopback");
    let addr = server.local_addr();
    let session_id = server.session_id().to_string();
    let handle = server.spawn().expect("spawn server");

    let list_resp = post_mcp(
        addr,
        &session_id,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} }),
    );
    assert_eq!(list_resp["result"]["tools"].as_array().map(Vec::len), Some(21));

    let call_resp = post_mcp(
        addr,
        &session_id,
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "audio.neural_stem_separate",
                "arguments": {
                    "clip_id": "clip_podcast_01",
                    "stem_mode": "6_stem",
                    "duration_ms": 30000.0,
                    "solo_stems": ["vocals"],
                    "emit_patch": true
                }
            }
        }),
    );
    let sc = &call_resp["result"]["structuredContent"];
    assert_eq!(sc["stem_mode"], "6_stem");
    assert_eq!(sc["stem_count"], 6);
    assert_eq!(sc["unity_zero_lsb_bypass"], false);
    assert_eq!(sc["within_mobile_ram_cap"], true);
    assert_eq!(sc["dry_run_patch"].as_array().map(Vec::len), Some(6));

    // Negative dispatch: GPL/MMAudio model blocked with JSON-RPC -32602.
    let blocked = post_mcp(
        addr,
        &session_id,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "audio.neural_stem_separate",
                "arguments": {
                    "clip_id": "clip_podcast_01",
                    "model_id": "MMAudio-v1",
                    "license": "CC-BY-NC-4.0"
                }
            }
        }),
    );
    assert_eq!(blocked["error"]["code"], -32602);
    drop(handle);
}

#[test]
fn neural_stem_unity_bypass_and_license_firewall_enforce_strict_invariants() {
    let unity_req = parse_neural_stem_request(&json!({
        "clip_id": "clip_clean_01",
        "stem_mode": "4_stem",
        "model_id": "htdemucs-int8",
        "license": "MIT"
    }))
    .expect("valid unity request");
    let unity_out = execute_neural_stem_separate(&unity_req);
    assert_eq!(unity_out["unity_zero_lsb_bypass"], true);
    assert_eq!(unity_out["stem_count"], 4);

    assert_eq!(
        validate_neural_stem_firewall("capstudio-spectral-fallback", "Apache-2.0"),
        Ok("Apache-2.0")
    );
    for (model, lic) in [
        ("mm_audio_large", "MIT"),
        ("audiocraft-musicgen", "MIT"),
        ("htdemucs-int8", "GPL-3.0"),
        ("htdemucs-int8", "CC-BY-NC-4.0"),
        ("spleeter-gpl", "LGPL-2.1"),
    ] {
        assert!(
            validate_neural_stem_firewall(model, lic).is_err(),
            "expected firewall block for {model}/{lic}"
        );
    }

    assert!(parse_neural_stem_request(&json!({ "clip_id": "c1", "stem_mode": "8_stem" })).is_err());
    assert!(parse_neural_stem_request(&json!({ "clip_id": "c1", "gains": { "vocals": 9.5 } })).is_err());
    assert!(parse_neural_stem_request(&json!({ "clip_id": "c1", "muted_stems": ["synth"] })).is_err());
}
