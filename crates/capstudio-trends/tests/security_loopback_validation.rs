// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use capstudio_trends::http_fetch::FeedHttpFetcher;

#[test]
fn loopback_fetcher_rejects_control_chars_backslash_authority_and_metadata_ip() {
    let fetcher = FeedHttpFetcher::for_loopback_testing(Duration::from_secs(2), 65_536);
    assert!(
        fetcher
            .fetch_feed_signals("http://127.0.0.1\\@evil.example/feed", 24)
            .is_err()
    );
    assert!(
        fetcher
            .fetch_feed_signals("http://localhost\r\nX-Injected: 1/feed", 24)
            .is_err()
    );
    assert!(
        fetcher
            .fetch_feed_signals("http://169.254.169.254/latest/meta-data/", 24)
            .is_err()
    );
}
