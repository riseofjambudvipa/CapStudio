// SPDX-License-Identifier: Apache-2.0
// CapStudio — Script-to-Timeline Auto-Assembly Aligner E2E Tests

use capstudio_timeline::{
    align_script_to_timeline, tokenize_script_text, ScriptAlignConfig, ScriptAlignError,
    ScriptLine, TakeTranscript, TranscriptToken, MAX_DP_MATRIX_CELLS,
};

fn tok(words: &[(&str, u64, u64)]) -> Vec<TranscriptToken> {
    words
        .iter()
        .map(|(text, start_ms, end_ms)| TranscriptToken {
            text: (*text).to_owned(),
            start_ms: *start_ms,
            end_ms: *end_ms,
        })
        .collect()
}

fn line(id: &str, text: &str) -> ScriptLine {
    ScriptLine {
        line_id: id.into(),
        text: text.into(),
    }
}

#[test]
fn english_multi_take_selects_best_take_and_assembles_sequentially() {
    let script = vec![
        line("L1", "Welcome back to CapStudio!"),
        line("L2", "Today we build fast timelines."),
    ];
    let takes = vec![
        TakeTranscript {
            take_id: "take_a".into(),
            tokens: tok(&[
                ("um", 0, 200),
                ("welcome", 200, 500),
                ("to", 500, 650),
                ("today", 1000, 1300),
                ("we", 1300, 1450),
                ("build", 1450, 1750),
                ("fast", 1750, 2000),
                ("timelines", 2000, 2500),
            ]),
        },
        TakeTranscript {
            take_id: "take_b".into(),
            tokens: tok(&[
                ("Welcome", 100, 400),
                ("back", 400, 650),
                ("to", 650, 800),
                ("CapStudio!", 800, 1400),
                ("today", 2000, 2300),
                ("we", 2300, 2450),
                ("build", 2450, 2750),
            ]),
        },
    ];
    let plan = align_script_to_timeline(&script, &takes, &ScriptAlignConfig::default())
        .expect("alignment must succeed");
    assert!(plan.unmatched_line_ids.is_empty());
    assert_eq!(plan.segments.len(), 2);

    let (s1, s2) = (&plan.segments[0], &plan.segments[1]);
    assert_eq!((s1.line_id.as_str(), s1.take_id.as_str()), ("L1", "take_b"));
    assert_eq!((s1.sw_score, s1.edit_distance), (8, 0));
    assert!((s1.coverage - 1.0).abs() < 1e-9);
    assert_eq!(
        (
            s1.source_in_ms,
            s1.source_out_ms,
            s1.timeline_start_ms,
            s1.timeline_end_ms
        ),
        (0, 1550, 0, 1550)
    );

    assert_eq!((s2.line_id.as_str(), s2.take_id.as_str()), ("L2", "take_a"));
    assert_eq!((s2.sw_score, s2.edit_distance), (10, 0));
    assert!((s2.coverage - 1.0).abs() < 1e-9);
    assert_eq!(
        (
            s2.source_in_ms,
            s2.source_out_ms,
            s2.timeline_start_ms,
            s2.timeline_end_ms
        ),
        (900, 2650, 1550, 3300)
    );
    assert_eq!(plan.total_duration_ms, 3300);
    assert!((plan.mean_coverage - 1.0).abs() < 1e-9);
}

#[test]
fn hindi_devanagari_preserves_matras_and_conjuncts() {
    let text = "नमस्ते भारत, आज का वीडियो शानदार है।";
    assert_eq!(
        tokenize_script_text(text),
        vec!["नमस्ते", "भारत", "आज", "का", "वीडियो", "शानदार", "है"]
    );
    let takes = vec![TakeTranscript {
        take_id: "hi_take_1".into(),
        tokens: tok(&[
            ("ओह", 0, 150),
            ("नमस्ते", 200, 550),
            ("भारत,", 550, 900),
            ("आज", 950, 1150),
            ("का", 1150, 1300),
            ("वीडियो", 1300, 1700),
            ("शानदार", 1700, 2150),
            ("है।", 2150, 2400),
        ]),
    }];
    let cfg = ScriptAlignConfig {
        pre_roll_ms: 50,
        post_roll_ms: 100,
        ..ScriptAlignConfig::default()
    };
    let plan = align_script_to_timeline(&[line("HI1", text)], &takes, &cfg)
        .expect("Hindi alignment succeeds");
    let seg = &plan.segments[0];
    assert_eq!((seg.take_id.as_str(), seg.sw_score, seg.edit_distance), ("hi_take_1", 14, 0));
    assert!((seg.coverage - 1.0).abs() < 1e-9);
    assert_eq!((seg.source_in_ms, seg.source_out_ms), (150, 2500));
}

#[test]
fn handle_padding_saturates_at_zero_and_tracks_unmatched_lines() {
    let script = vec![
        line("matched", "alpha beta"),
        line("missing", "quantum spaceship"),
        line("punct_only", "। । ... !!!"),
    ];
    let takes = vec![TakeTranscript {
        take_id: "t1".into(),
        tokens: tok(&[("alpha", 20, 250), ("beta", 250, 500)]),
    }];
    let plan = align_script_to_timeline(&script, &takes, &ScriptAlignConfig::default())
        .expect("alignment succeeds");
    assert_eq!(plan.segments.len(), 1);
    assert_eq!((plan.segments[0].source_in_ms, plan.segments[0].source_out_ms), (0, 650));
    assert_eq!(plan.unmatched_line_ids, vec!["missing", "punct_only"]);
}

#[test]
fn deterministic_tie_break_prefers_earlier_take() {
    let takes = vec![
        TakeTranscript {
            take_id: "first".into(),
            tokens: tok(&[("hello", 100, 300), ("world", 300, 600)]),
        },
        TakeTranscript {
            take_id: "second".into(),
            tokens: tok(&[("hello", 100, 300), ("world", 300, 600)]),
        },
    ];
    let plan = align_script_to_timeline(
        &[line("L1", "hello world")],
        &takes,
        &ScriptAlignConfig::default(),
    )
    .expect("alignment succeeds");
    assert_eq!(plan.segments[0].take_id, "first");
}

#[test]
fn fail_closed_validation_errors() {
    let cfg = ScriptAlignConfig::default();
    let l1 = [line("L1", "hello")];
    let t1 = [TakeTranscript {
        take_id: "t1".into(),
        tokens: tok(&[("hello", 0, 100)]),
    }];
    assert_eq!(
        align_script_to_timeline(&[], &t1, &cfg),
        Err(ScriptAlignError::EmptyScript)
    );
    assert_eq!(
        align_script_to_timeline(&l1, &[], &cfg),
        Err(ScriptAlignError::EmptyTakes)
    );
    assert_eq!(
        align_script_to_timeline(
            &l1,
            &[TakeTranscript {
                take_id: "  ".into(),
                tokens: tok(&[("hello", 0, 100)]),
            }],
            &cfg
        ),
        Err(ScriptAlignError::EmptyTakeId)
    );
    for (s, e) in [(500, 500), (600, 400)] {
        assert_eq!(
            align_script_to_timeline(
                &l1,
                &[TakeTranscript {
                    take_id: "bad_ts".into(),
                    tokens: tok(&[("hello", s, e)]),
                }],
                &cfg
            ),
            Err(ScriptAlignError::InvalidTimestamp {
                take_id: "bad_ts".into(),
                start_ms: s,
                end_ms: e,
            })
        );
    }
    for bad in [
        ScriptAlignConfig { match_score: 0, ..cfg.clone() },
        ScriptAlignConfig { mismatch_penalty: 0, ..cfg.clone() },
        ScriptAlignConfig { gap_penalty: 1, ..cfg.clone() },
    ] {
        assert!(matches!(
            align_script_to_timeline(&l1, &t1, &bad),
            Err(ScriptAlignError::InvalidConfig { .. })
        ));
    }

    // 1001 * 2001 = 2_003_001 > MAX_DP_MATRIX_CELLS (2_000_000)
    let big_script = [line(
        "big",
        &std::iter::repeat_n("word", 1000).collect::<Vec<_>>().join(" "),
    )];
    let big_take = [TakeTranscript {
        take_id: "big_take".into(),
        tokens: (0..2000u64)
            .map(|i| TranscriptToken {
                text: "word".into(),
                start_ms: i * 10,
                end_ms: (i + 1) * 10,
            })
            .collect(),
    }];
    assert_eq!(
        align_script_to_timeline(&big_script, &big_take, &cfg),
        Err(ScriptAlignError::MatrixLimitExceeded {
            cells: 1001 * 2001,
            limit: MAX_DP_MATRIX_CELLS,
        })
    );
}
