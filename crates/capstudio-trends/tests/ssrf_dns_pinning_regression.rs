// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use capstudio_trends::error::TrendsError;
use capstudio_trends::http_fetch::FeedHttpFetcher;

#[test]
fn production_fetcher_blocks_loopback_and_private_targets() {
    let fetcher = FeedHttpFetcher::new(Duration::from_secs(2), 64 * 1024);
    for url in [
        "http://127.0.0.1:8080/feed.xml",
        "http://localhost:8080/feed.xml",
        "http://169.254.169.254/latest/meta-data/",
        "http://10.0.0.1/feed.xml",
    ] {
        let err = fetcher
            .fetch_feed_signals(url, 2)
            .expect_err("production fetcher must reject non-public SSRF target");
        assert!(
            matches!(err, TrendsError::UnsafeSignalUrl { .. }),
            "expected UnsafeSignalUrl for {url}, got {err:?}"
        );
    }
}

#[test]
fn loopback_testing_fetcher_succeeds_against_local_rss_server() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test server");
    let addr = listener.local_addr().expect("local addr");
    let handle = thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut req_buf = [0_u8; 512];
            let _ = stream.read(&mut req_buf);
            let body = r#"<?xml version="1.0"?><rss version="2.0"><channel><item><title>AI Editing Trend</title><link>https://example.com/ai</link></item></channel></rss>"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let fetcher = FeedHttpFetcher::for_loopback_testing(Duration::from_secs(3), 64 * 1024);
    let url = format!("http://127.0.0.1:{}/feed.xml", addr.port());
    let signals = fetcher
        .fetch_feed_signals(&url, 1)
        .expect("loopback test fetcher should parse local RSS");
    assert_eq!(signals.len(), 1);
    assert_eq!(signals[0].title, "AI Editing Trend");
    let _ = handle.join();
}
