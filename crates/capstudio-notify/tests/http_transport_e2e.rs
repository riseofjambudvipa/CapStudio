// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use capstudio_notify::{
    ApprovalPreviewMessage, NotifyError, NotifyHttpClient, TelegramApprovalAdapter,
};

fn sample_preview() -> ApprovalPreviewMessage {
    ApprovalPreviewMessage {
        job_id: "job_live_2026".to_string(),
        title: "CapStudio Live Render".to_string(),
        duration_sec: 30,
        target_platforms: vec!["YouTube Shorts".to_string()],
        summary: "Export clean (scrub sk-or-v1-secret42)".to_string(),
    }
}

fn spawn_notify_server(status_line: &'static str, body: String) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept client");
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .expect("set timeout");
        let mut collected = Vec::new();
        let mut chunk = [0_u8; 2048];
        let mut expected_total: Option<usize> = None;
        loop {
            let n = stream.read(&mut chunk).unwrap_or(0);
            if n == 0 {
                break;
            }
            collected.extend_from_slice(&chunk[..n]);
            if expected_total.is_none()
                && let Some(pos) = collected.windows(4).position(|w| w == b"\r\n\r\n")
            {
                let header_end = pos + 4;
                let headers_str = String::from_utf8_lossy(&collected[..header_end]);
                let content_len = headers_str
                    .lines()
                    .find_map(|line| {
                        let (k, v) = line.split_once(':')?;
                        if k.trim().eq_ignore_ascii_case("content-length") {
                            v.trim().parse::<usize>().ok()
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0);
                expected_total = Some(header_end + content_len);
            }
            if let Some(total) = expected_total
                && collected.len() >= total
            {
                break;
            }
        }
        let req_raw = String::from_utf8_lossy(&collected).to_string();
        let resp = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).expect("write response");
        req_raw
    });
    (format!("http://127.0.0.1:{}", addr.port()), handle)
}

#[test]
fn live_tcp_telegram_delivery_sends_redacted_payload_and_returns_safe_receipt() {
    let token = "123456789:ABCDEF_live_test_token_99";
    let adapter = TelegramApprovalAdapter::new(token, 777_888).expect("valid adapter");
    let (base_url, handle) = spawn_notify_server("200 OK", r#"{"ok":true}"#.to_string());

    let client = NotifyHttpClient::with_timeout(Duration::from_secs(5));
    let receipt = client
        .send_telegram_preview_with_base(&adapter, &base_url, token, &sample_preview(), true)
        .expect("live loopback telegram send succeeds");

    assert_eq!(receipt.channel, "telegram");
    assert_eq!(receipt.status_code, 200);
    assert_eq!(receipt.job_id, "job_live_2026");
    assert!(!receipt.redacted_endpoint.contains("ABCDEF_live_test_token_99"));
    assert!(receipt.redacted_endpoint.contains("[REDACTED_BOT_TOKEN]"));

    let raw_req = handle.join().expect("server thread");
    assert!(raw_req.starts_with(&format!("POST /bot{token}/sendMessage HTTP/1.1")));
    assert!(!raw_req.contains("sk-or-v1-secret42"));
    assert!(raw_req.contains("capstudio:approve:job_live_2026"));
}

#[test]
fn notify_http_client_blocks_ssrf_and_handles_http_failures_without_token_leak() {
    let token = "123456789:ABCDEF_live_test_token_99";
    let adapter = TelegramApprovalAdapter::new(token, 777_888).expect("valid adapter");
    let client = NotifyHttpClient::with_timeout(Duration::from_secs(5));

    // Negative 1: Non-Telegram base URL blocked when allow_loopback is false.
    assert!(matches!(
        client.send_telegram_preview_with_base(
            &adapter,
            "http://127.0.0.1:9999",
            token,
            &sample_preview(),
            false
        ),
        Err(NotifyError::UnsafeWebhookUrl)
    ));

    // Negative 2: Non-Discord webhook URL blocked before any network I/O.
    assert!(matches!(
        client.send_discord_webhook("http://127.0.0.1:9999/webhook", &sample_preview()),
        Err(NotifyError::UnsafeWebhookUrl)
    ));

    // Negative 3: HTTP 403 returns scrubbed HttpTransport error.
    let (base_url, handle) = spawn_notify_server("403 Forbidden", r#"{"ok":false}"#.to_string());
    let err = client
        .send_telegram_preview_with_base(&adapter, &base_url, token, &sample_preview(), true)
        .expect_err("403 must fail");
    let _ = handle.join();
    match err {
        NotifyError::HttpTransport { detail } => {
            assert!(detail.contains("403"));
            assert!(!detail.contains("ABCDEF_live_test_token_99"));
        }
        other => panic!("unexpected error variant: {other:?}"),
    }
}
