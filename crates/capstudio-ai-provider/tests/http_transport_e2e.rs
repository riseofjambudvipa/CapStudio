// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::thread;
use std::time::Duration;

use capstudio_ai_provider::{HttpLlmClient, LocalOpenAiCompatibleProvider, LocalSecretRedactor};
use capstudio_api::{ApiError, ChatMessage, ChatRole, LlmRequest};

fn read_full_http_request(stream: &mut std::net::TcpStream) -> String {
    let mut raw = Vec::with_capacity(4096);
    let mut chunk = [0_u8; 2048];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if header_end.is_none()
                    && let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    let end = pos + 4;
                    header_end = Some(end);
                    let headers = String::from_utf8_lossy(&raw[..end]);
                    for line in headers.lines() {
                        if let Some((k, v)) = line.split_once(':')
                            && k.trim().eq_ignore_ascii_case("content-length")
                        {
                            content_len = v.trim().parse().unwrap_or(0);
                        }
                    }
                }
                if let Some(end) = header_end
                    && raw.len() >= end + content_len
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&raw).to_string()
}

fn spawn_one_shot_http_server(
    status_line: &'static str,
    body: String,
) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept client");
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .expect("set timeout");
        let received = read_full_http_request(&mut stream);

        let resp = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).expect("write response");
        let _ = stream.flush();
        let _ = stream.shutdown(Shutdown::Write);
        let mut drain = [0_u8; 64];
        while stream.read(&mut drain).unwrap_or(0) > 0 {}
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
