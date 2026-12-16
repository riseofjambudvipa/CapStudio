// SPDX-License-Identifier: Apache-2.0

//! End-to-end positive and negative tests for the Viral Hook-Score & Retention Pacing Analyzer.

use capstudio_publish::PublishError;
use capstudio_publish::retention_analyzer::{
    CaptionWordTiming, PacingFixKind, RetentionPlatform, VisualEvent, VisualEventKind,
    analyze_retention,
};

fn word(text: &str, start_ms: u64, end_ms: u64, has_emoji: bool, has_sfx: bool) -> CaptionWordTiming {
    CaptionWordTiming {
        text: text.to_owned(),
        start_ms,
        end_ms,
        has_emoji,
        has_sfx,
    }
}

fn event(timestamp_ms: u64, kind: VisualEventKind) -> VisualEvent {
    VisualEvent { timestamp_ms, kind }
}

fn build_high_energy_short_words() -> Vec<CaptionWordTiming> {
    // 41 words over 15,000 ms (~164 WPM), starting at 0 ms with emoji + SFX punctuation.
    (0..41u64)
        .map(|i| {
            let start_ms = i * 363;
            word(&format!("word{i}"), start_ms, (start_ms + 330).min(15_000), i % 5 == 0, i % 6 == 1)
        })
        .collect()
}

fn build_high_energy_short_events() -> Vec<VisualEvent> {
    vec![
        event(0, VisualEventKind::HookTitle),
        event(2_000, VisualEventKind::Cut),
        event(4_000, VisualEventKind::Zoom),
        event(6_000, VisualEventKind::Broll),
        event(8_000, VisualEventKind::Cut),
        event(10_000, VisualEventKind::Zoom),
        event(12_000, VisualEventKind::Cut),
        event(14_000, VisualEventKind::Zoom),
    ]
}

#[test]
fn high_energy_short_scores_above_80_with_zero_dead_air() {
    let words = build_high_energy_short_words();
    let events = build_high_energy_short_events();

    let report = analyze_retention(15_000, RetentionPlatform::YoutubeShorts, &words, &events)
        .expect("high-energy short should analyze cleanly");

    assert!(report.overall_score_0_to_100 > 80, "overall={}", report.overall_score_0_to_100);
    assert!(report.hook_3s_score_0_to_100 >= 85, "hook={}", report.hook_3s_score_0_to_100);
    assert!((140.0..=190.0).contains(&report.hook_wpm), "hook_wpm={}", report.hook_wpm);
    assert_eq!(report.dead_air_ms, 0);
    assert!(report.longest_static_span_ms <= 2_500);
    assert!(report.visual_changes_per_10s >= 4.0);
    assert!(report.suggestions.is_empty());
}

#[test]
fn slow_monotonous_short_scores_below_55_and_emits_sorted_non_overlapping_fixes() {
    // 1.8s dead air opening, slow delivery, mid-clip gap, and a 6s+ static visual span.
    let words = vec![
        word("um", 1_800, 2_300, false, false),
        word("today", 2_500, 3_100, false, false),
        word("we", 4_200, 4_700, false, false),
        word("talk", 5_000, 5_800, false, false),
        word("slowly", 6_200, 14_800, false, false),
    ];
    let events = vec![event(9_000, VisualEventKind::Cut)];

    let report = analyze_retention(15_000, RetentionPlatform::TikTok, &words, &events)
        .expect("slow clip should analyze cleanly");

    assert!(report.overall_score_0_to_100 < 55, "overall={}", report.overall_score_0_to_100);
    assert!(report.dead_air_ms >= 1_800);
    assert!(report.longest_static_span_ms >= 6_000);

    let has_hook_fix = report.suggestions.iter().any(|s| s.kind == PacingFixKind::BoostHookOpening);
    let has_dead_air_fix = report.suggestions.iter().any(|s| s.kind == PacingFixKind::TrimDeadAir);
    let has_visual_fix = report
        .suggestions
        .iter()
        .any(|s| matches!(s.kind, PacingFixKind::InsertAutoZoom | PacingFixKind::InsertBroll));
    assert!(has_hook_fix, "expected BoostHookOpening suggestion");
    assert!(has_dead_air_fix, "expected TrimDeadAir suggestion");
    assert!(has_visual_fix, "expected InsertAutoZoom or InsertBroll suggestion");

    for pair in report.suggestions.windows(2) {
        assert!(pair[0].start_ms < pair[0].end_ms);
        assert!(pair[0].end_ms <= pair[1].start_ms);
    }

    let repeat = analyze_retention(15_000, RetentionPlatform::TikTok, &words, &events)
        .expect("repeat analysis");
    assert_eq!(report, repeat);
}

#[test]
fn platform_dead_air_thresholds_distinguish_short_form_from_youtube_long() {
    // 900 ms pause: flagged on short-form (>650 ms), tolerated on YoutubeLong (<=1200 ms).
    let words = vec![
        word("intro", 0, 2_000, true, true),
        word("body", 2_900, 6_000, false, false),
    ];
    let events = vec![event(2_000, VisualEventKind::Cut)];

    let short_report = analyze_retention(6_000, RetentionPlatform::InstagramReels, &words, &events)
        .expect("reels analysis");
    let long_report = analyze_retention(6_000, RetentionPlatform::YoutubeLong, &words, &events)
        .expect("youtube long analysis");

    assert_eq!(short_report.dead_air_ms, 900);
    assert_eq!(long_report.dead_air_ms, 0);
}

#[test]
fn rejects_zero_duration_inverted_words_out_of_bounds_events_and_empty_words() {
    let valid_word = word("hello", 0, 400, false, false);

    assert!(matches!(
        analyze_retention(0, RetentionPlatform::YoutubeShorts, std::slice::from_ref(&valid_word), &[]),
        Err(PublishError::InvalidRetentionTimeline { .. })
    ));
    assert!(matches!(
        analyze_retention(10_000, RetentionPlatform::InstagramReels, &[], &[]),
        Err(PublishError::InvalidRetentionTimeline { .. })
    ));
    let inverted = word("bad", 500, 500, false, false);
    assert!(matches!(
        analyze_retention(10_000, RetentionPlatform::YoutubeShorts, &[inverted], &[]),
        Err(PublishError::InvalidRetentionTimeline { .. })
    ));
    let oob_event = event(10_001, VisualEventKind::Cut);
    assert!(matches!(
        analyze_retention(10_000, RetentionPlatform::YoutubeLong, &[valid_word], &[oob_event]),
        Err(PublishError::InvalidRetentionTimeline { .. })
    ));
}
