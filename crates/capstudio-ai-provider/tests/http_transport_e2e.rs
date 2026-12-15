// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use capstudio_ai_provider::{HttpLlmClient, LocalOpenAiCompatibleProvider, LocalSecretRedactor};
use capstudio_api::{ApiError, ChatMessage, ChatRole, LlmRequest};

fn spawn_one_shot_http_server(status_line: &'static str, body: String) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept client");
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .expect("set timeout");
        let mut buf = [0_u8; 8192];
        let n = stream.read(&mut buf).unwrap_or(0);
        let received = String::from_utf8_lossy(&buf[..n]).to_string();

        let resp = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).expect("write response");
        received
    });
    (format!("http://127.0.0.1:{}/v1", addr.port()), handle)
}

#[test]
fn live_tcp_llm_client_completes_request_and_parses_tokens() {
    let response_json = r#"{"model":"llama3.2","choices":[{"message":{"role":"assistant","content":"Caption hook ready!"}}],"usage":{"prompt_tokens":14,"completion_tokens":5}}"#.to_string();
    let (base_url, handle) = spawn_one_shot_http_server("200 OK", response_json);

    let provider = LocalOpenAiCompatibleProvider::new(base_url);
    let client = HttpLlmClient::with_timeout(Duration::from_secs(5));
    let req = LlmRequest {
        model: "llama3.2".into(),
        max_tokens: 128,
        messages: vec![ChatMessage {
            role: ChatRole::User,
            content: "Write a 3-word viral hook".into(),
        }],
    };

    let completion = client
        .chat_completion(&provider, &req, Some("sk-local-test-123"), &LocalSecretRedactor)
        .expect("live loopback completion succeeds");

    assert_eq!(completion.provider_id, "local-openai");
    assert_eq!(completion.model, "llama3.2");
    assert_eq!(completion.content, "Caption hook ready!");
    assert_eq!(completion.prompt_tokens, 14);
    assert_eq!(completion.completion_tokens, 5);

    let raw_req = handle.join().expect("server thread");
    assert!(raw_req.starts_with("POST /v1/chat/completions HTTP/1.1"));
    assert!(raw_req.to_ascii_lowercase().contains("authorization: bearer sk-local-test-123"));
}

#[test]
fn llm_client_blocks_insecure_remote_http_and_redacts_api_keys_on_error() {
    let client = HttpLlmClient::with_timeout(Duration::from_secs(5));
    let req = LlmRequest {
        model: "llama3.2".into(),
        max_tokens: 64,
        messages: vec![ChatMessage {
            role: ChatRole::User,
            content: "Hello".into(),
        }],
    };

    // Negative 1: non-loopback plain http:// must be blocked before hitting network.
    let insecure_remote = LocalOpenAiCompatibleProvider::new("http://remote-llm.example.com/v1");
    let err = client
        .chat_completion(&insecure_remote, &req, Some("sk-or-v1-supersecret"), &LocalSecretRedactor)
        .expect_err("insecure remote http must fail");
    assert!(matches!(err, ApiError::ProviderError(msg) if msg.contains("insecure http://")));

    // Negative 2: HTTP 401 echoing API key must scrub the key from returned error.
    let err_body = r#"{"error":"invalid token sk-or-v1-supersecret999"}"#.to_string();
    let (base_url, handle) = spawn_one_shot_http_server("401 Unauthorized", err_body);
    let local = LocalOpenAiCompatibleProvider::new(base_url);
    let err = client
        .chat_completion(&local, &req, Some("sk-or-v1-supersecret999"), &LocalSecretRedactor)
        .expect_err("401 must fail");
    let _ = handle.join();
    match err {
        ApiError::ProviderError(msg) => {
            assert!(msg.contains("HTTP 401"));
            assert!(!msg.contains("sk-or-v1-supersecret999"));
            assert!(msg.contains("[REDACTED]"));
        }
        other => panic!("unexpected error variant: {other:?}"),
    }
}
