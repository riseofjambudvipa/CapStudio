// SPDX-License-Identifier: Apache-2.0

//! Autonomous topic & trend discovery engine (RSS/Atom parser, zero-duplicate topic queue,
//! and deterministic hook/angle scorer) for CapStudio.

pub mod error;
pub mod feed_parser;
pub mod hook_scorer;
pub mod http_fetch;
pub mod topic_queue;

pub use error::{TrendsError, TrendsResult};
pub use feed_parser::{
    RawTrendSignal, SignalSourceKind, parse_feed_xml, validate_public_signal_url,
};
pub use http_fetch::{FeedHttpFetcher, MAX_FEED_BODY_BYTES};
pub use hook_scorer::{
    HookScoringConfig, ScoredTopic, SuggestedAngle, classify_angle, score_topic_signal,
};
pub use topic_queue::{EnqueueOutcome, ZeroDuplicateTopicQueue, canonicalize_url};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_parser_parses_rss_and_atom_and_blocks_ssrf_urls() {
        let rss = r#"
        <rss version="2.0"><channel>
          <item>
            <title><![CDATA[Rust 1.95 Launches Faster GPU Video Pipelines]]></title>
            <link>https://example.org/news/rust-gpu?utm_source=rss</link>
            <description>Zero-GPL &amp; open-source video studio updates.</description>
          </item>
        </channel></rss>
        "#;
        let rss_items = parse_feed_xml(rss, 2).expect("valid RSS");
        assert_eq!(rss_items.len(), 1);
        assert_eq!(rss_items[0].source_kind, SignalSourceKind::Rss);
        assert!(rss_items[0].summary.contains("Zero-GPL & open-source"));

        let atom = r#"
        <feed xmlns="http://www.w3.org/2005/Atom">
          <entry>
            <title>How to Build Offline AI Captions in 5 Steps</title>
            <link href="https://creator.example.net/offline-captions" />
            <summary>Step-by-step tutorial for local ONNX captions.</summary>
          </entry>
        </feed>
        "#;
        let atom_items = parse_feed_xml(atom, 4).expect("valid Atom");
        assert_eq!(atom_items.len(), 1);
        assert_eq!(atom_items[0].source_kind, SignalSourceKind::Atom);

        // Negative: SSRF loopback URL and non-XML payloads must be blocked.
        let ssrf_rss = "<rss><item><title>Local</title><link>http://127.0.0.1/admin</link></item></rss>";
        assert!(matches!(
            parse_feed_xml(ssrf_rss, 1),
            Err(TrendsError::UnsafeSignalUrl { .. })
        ));
        assert!(matches!(
            parse_feed_xml("not xml at all", 1),
            Err(TrendsError::InvalidFeedXml { .. })
        ));
    }

    #[test]
    fn zero_duplicate_queue_merges_utm_and_paraphrased_duplicates_and_blocks_republish() {
        let mut queue =
            ZeroDuplicateTopicQueue::new(HookScoringConfig::default(), 0.70).expect("valid queue");

        let s1 = RawTrendSignal {
            title: "Rust 1.95 Launches Faster GPU Video Pipelines".to_owned(),
            source_url: "https://example.org/news/rust-gpu?utm_source=twitter".to_owned(),
            summary: "New release for creators.".to_owned(),
            age_hours: 1,
            source_kind: SignalSourceKind::Rss,
        };
        assert_eq!(queue.enqueue(s1).expect("insert"), EnqueueOutcome::InsertedNew);

        // Same URL with different tracking parameter merges instead of duplicating.
        let s2 = RawTrendSignal {
            title: "Completely Different Headline".to_owned(),
            source_url: "https://example.org/news/rust-gpu?ref=hn".to_owned(),
            summary: "Same link.".to_owned(),
            age_hours: 1,
            source_kind: SignalSourceKind::WebSignal,
        };
        assert_eq!(
            queue.enqueue(s2).expect("merge url dup"),
            EnqueueOutcome::MergedDuplicate
        );

        // Different outlet with near-identical title merges via Jaccard similarity.
        let s3 = RawTrendSignal {
            title: "Rust 1.95 Launches Faster GPU Video Pipelines Today".to_owned(),
            source_url: "https://another.example.com/rust-gpu-story".to_owned(),
            summary: "Corroborated story.".to_owned(),
            age_hours: 2,
            source_kind: SignalSourceKind::Atom,
        };
        assert_eq!(
            queue.enqueue(s3).expect("merge title dup"),
            EnqueueOutcome::MergedDuplicate
        );
        assert_eq!(queue.len(), 1);

        let top = queue.pop_best_for_production().expect("pop best");
        assert_eq!(top.corroboration_count, 3);
        assert_eq!(top.angle, SuggestedAngle::BreakingNews);

        // Negative: once published, re-enqueuing the same topic is skipped.
        let replay = RawTrendSignal {
            title: "Rust 1.95 Launches Faster GPU Video Pipelines".to_owned(),
            source_url: "https://example.org/news/rust-gpu".to_owned(),
            summary: "Repeat".to_owned(),
            age_hours: 3,
            source_kind: SignalSourceKind::Rss,
        };
        assert_eq!(
            queue.enqueue(replay).expect("skip published"),
            EnqueueOutcome::SkippedAlreadyPublished
        );
        assert!(queue.is_empty());
    }

    #[test]
    fn hook_scorer_ranks_niche_fresh_topics_above_stale_off_niche_and_rejects_bad_config() {
        let config = HookScoringConfig::default();
        let mut queue = ZeroDuplicateTopicQueue::new(config, 0.75).expect("valid queue");

        let stale_generic = RawTrendSignal {
            title: "Weekly Gardening Notes".to_owned(),
            source_url: "https://garden.example.org/weekly".to_owned(),
            summary: "Flowers and soil.".to_owned(),
            age_hours: 70,
            source_kind: SignalSourceKind::Rss,
        };
        let hot_niche = RawTrendSignal {
            title: "Rust GPU vs CPU: 5x Faster Free AI Video Editing".to_owned(),
            source_url: "https://tech.example.org/rust-gpu-vs-cpu".to_owned(),
            summary: "Benchmark for creators.".to_owned(),
            age_hours: 1,
            source_kind: SignalSourceKind::Rss,
        };

        queue.enqueue(stale_generic).expect("insert stale");
        queue.enqueue(hot_niche).expect("insert hot");

        let winner = queue.pop_best_for_production().expect("winner");
        assert_eq!(winner.angle, SuggestedAngle::Comparison);
        assert!(winner.title.contains("Rust GPU vs CPU"));
        assert!(winner.hook_score > 70.0);

        // Negative: invalid Jaccard threshold and zero freshness horizon are rejected.
        assert!(matches!(
            ZeroDuplicateTopicQueue::new(HookScoringConfig::default(), 0.0),
            Err(TrendsError::InvalidConfig { .. })
        ));
        assert!(matches!(
            ZeroDuplicateTopicQueue::new(
                HookScoringConfig {
                    freshness_horizon_hours: 0,
                    ..HookScoringConfig::default()
                },
                0.7
            ),
            Err(TrendsError::InvalidConfig { .. })
        ));
    }
}
