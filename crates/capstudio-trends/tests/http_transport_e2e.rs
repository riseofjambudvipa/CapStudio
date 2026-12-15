// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use capstudio_trends::{FeedHttpFetcher, SignalSourceKind, TrendsError};

fn spawn_feed_server(status_line: &'static str, body: String) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept client");
        let mut buf = [0_u8; 4096];
        let _ = stream.read(&mut buf);
        let resp = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: application/rss+xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).expect("write response");
    });
    (format!("http://127.0.0.1:{}/feed.xml", addr.port()), handle)
}

#[test]
fn live_tcp_feed_fetcher_downloads_and_parses_rss_signals() {
    let rss = r#"<rss version="2.0"><channel>
      <item>
        <title>Zero-GPL Rust Video Studio Reaches Milestone 5</title>
        <link>https://creator.example.org/rust-video-m5</link>
        <description>Live rustls feed ingestion works offline and online.</description>
      </item>
    </channel></rss>"#
        .to_string();

    let (url, handle) = spawn_feed_server("200 OK", rss);
    let fetcher = FeedHttpFetcher::for_loopback_testing(Duration::from_secs(5), 64 * 1024);
    let signals = fetcher
        .fetch_feed_signals(&url, 2)
        .expect("live loopback RSS fetch succeeds");
    handle.join().expect("server thread");

    assert_eq!(signals.len(), 1);
    assert_eq!(signals[0].source_kind, SignalSourceKind::Rss);
    assert!(signals[0].title.contains("Milestone 5"));
}

#[test]
fn production_feed_fetcher_blocks_ssrf_and_handles_http_errors() {
    // Negative 1: Default production fetcher blocks loopback & cloud metadata SSRF URLs.
    let prod_fetcher = FeedHttpFetcher::default();
    assert!(matches!(
        prod_fetcher.fetch_feed_signals("http://127.0.0.1:8080/rss.xml", 1),
        Err(TrendsError::UnsafeSignalUrl { .. })
    ));
    assert!(matches!(
        prod_fetcher.fetch_feed_signals("http://169.254.169.254/latest/meta-data/", 1),
        Err(TrendsError::UnsafeSignalUrl { .. })
    ));

    // Negative 2: Non-2xx status returns HttpTransport error cleanly.
    let (url, handle) = spawn_feed_server("503 Service Unavailable", "overloaded".to_string());
    let test_fetcher = FeedHttpFetcher::for_loopback_testing(Duration::from_secs(5), 64 * 1024);
    let err = test_fetcher
        .fetch_feed_signals(&url, 1)
        .expect_err("503 must fail");
    handle.join().expect("server thread");
    assert!(matches!(err, TrendsError::HttpTransport { detail } if detail.contains("503")));
}
