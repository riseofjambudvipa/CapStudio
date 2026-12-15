// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_api::{ApiError, Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_timeline::{TimelineEngine, TimelineSnapshot};

fn abs_delta(a: RationalTime, b: RationalTime) -> RationalTime {
    if a >= b {
        a.checked_sub(b).unwrap()
    } else {
        b.checked_sub(a).unwrap()
    }
}

#[test]
fn rejects_nested_groups_unmatched_commit_and_history_ops_while_group_open() {
    let mut engine = TimelineEngine::new();

    // Negative: CommitGroup with no active group.
    assert!(matches!(
        engine.execute(TimelineCommand::CommitGroup),
        Err(ApiError::TransactionError(_))
    ));

    // Open a valid transaction group.
    engine
        .execute(TimelineCommand::BeginGroup {
            label: "outer-ai-turn".into(),
        })
        .unwrap();

    // Negative: Nested BeginGroup MUST be rejected.
    assert!(matches!(
        engine.execute(TimelineCommand::BeginGroup {
            label: "nested-group".into(),
        }),
        Err(ApiError::TransactionError(_))
    ));

    // Negative: Undo and Redo while a group is open MUST be rejected.
    assert!(matches!(
        engine.execute(TimelineCommand::Undo),
        Err(ApiError::TransactionError(_))
    ));
    assert!(matches!(
        engine.execute(TimelineCommand::Redo),
        Err(ApiError::TransactionError(_))
    ));

    // Closing the outer group succeeds cleanly.
    engine.execute(TimelineCommand::CommitGroup).unwrap();

    // Negative: Empty undo/redo stack returns HistoryEmpty.
    assert!(matches!(
        engine.execute(TimelineCommand::Undo),
        Err(ApiError::HistoryEmpty(_))
    ));
    assert!(matches!(
        engine.execute(TimelineCommand::Redo),
        Err(ApiError::HistoryEmpty(_))
    ));
}

#[test]
fn hundred_step_undo_redo_cycle_preserves_exact_snapshots_at_ntsc_timebases() {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Main Video".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();

    let mut snapshots: Vec<TimelineSnapshot> = Vec::with_capacity(101);
    snapshots.push(engine.snapshot().clone());

    let clip_dur = RationalTime::from_frames(30, 30_000, 1_001).unwrap();
    for step in 0..100_i64 {
        let start = RationalTime::from_frames(step * 30, 30_000, 1_001).unwrap();
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: format!("clip_{step:03}"),
                track_id: "v1".into(),
                asset_ref: format!("media://take_{step:03}.mp4"),
                start,
                duration: clip_dur,
                source_in: RationalTime::ZERO,
            }))
            .unwrap();
        snapshots.push(engine.snapshot().clone());
    }
    assert_eq!(engine.snapshot().clips.len(), 100);

    // Undo all 100 clip additions step-by-step and verify exact snapshot match.
    for expected in snapshots[0..100].iter().rev() {
        engine.execute(TimelineCommand::Undo).unwrap();
        assert_eq!(engine.snapshot(), expected);
    }
    assert_eq!(engine.snapshot().clips.len(), 0);

    // Redo all 100 clip additions step-by-step and verify exact snapshot match.
    for expected in &snapshots[1..=100] {
        engine.execute(TimelineCommand::Redo).unwrap();
        assert_eq!(engine.snapshot(), expected);
    }
    assert_eq!(engine.snapshot().clips.len(), 100);

    // Boundary negative check: Redo at tip must fail with HistoryEmpty.
    assert!(matches!(
        engine.execute(TimelineCommand::Redo),
        Err(ApiError::HistoryEmpty(_))
    ));
}

#[test]
fn multitrack_av_sync_remains_under_15ms_across_23_976_ntsc_cuts_and_rejects_bad_splits() {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Video 23.976".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "a1".into(),
            name: "Audio 48kHz".into(),
            kind: TrackKind::Audio,
        }))
        .unwrap();

    let av_limit = RationalTime::new(15, 1_000).unwrap();
    let sample_rate = 48_000_i64;

    // Place 50 sequential paired video (23.976 fps) + audio (48 kHz) clips.
    for i in 0..50_i64 {
        let v_start = RationalTime::from_frames(i * 24, 24_000, 1_001).unwrap();
        let v_dur = RationalTime::from_frames(24, 24_000, 1_001).unwrap();

        let a_start_samples =
            ((i128::from(v_start.num()) * i128::from(sample_rate) + i128::from(v_start.den()) / 2)
                / i128::from(v_start.den())) as i64;
        let a_end = v_start.checked_add(v_dur).unwrap();
        let a_end_samples =
            ((i128::from(a_end.num()) * i128::from(sample_rate) + i128::from(a_end.den()) / 2)
                / i128::from(a_end.den())) as i64;

        let a_start = RationalTime::new(a_start_samples, sample_rate).unwrap();
        let a_dur = RationalTime::new(a_end_samples - a_start_samples, sample_rate).unwrap();

        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: format!("v_{i:02}"),
                track_id: "v1".into(),
                asset_ref: "media://cam.mp4".into(),
                start: v_start,
                duration: v_dur,
                source_in: v_start,
            }))
            .unwrap();
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: format!("a_{i:02}"),
                track_id: "a1".into(),
                asset_ref: "media://mic.wav".into(),
                start: a_start,
                duration: a_dur,
                source_in: a_start,
            }))
            .unwrap();

        assert!(abs_delta(v_start, a_start) < av_limit);
        let v_end = engine.snapshot().clips[&format!("v_{i:02}")].end().unwrap();
        let a_clip_end = engine.snapshot().clips[&format!("a_{i:02}")].end().unwrap();
        assert!(abs_delta(v_end, a_clip_end) < av_limit);
    }

    // Negative: Splitting outside clip bounds must fail with InvariantViolation.
    assert!(matches!(
        engine.execute(TimelineCommand::SplitClip {
            clip_id: "v_00".into(),
            at: RationalTime::ZERO,
            new_clip_id: "v_00_bad".into(),
        }),
        Err(ApiError::InvariantViolation(_))
    ));
}

#[test]
fn history_branching_clears_redo_stack_and_enforces_exact_adjacency_vs_single_tick_overlap() {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Main Video".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();

    let clip_dur = RationalTime::from_frames(30, 30_000, 1_001).unwrap();
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "c1".into(),
            track_id: "v1".into(),
            asset_ref: "media://a.mp4".into(),
            start: RationalTime::ZERO,
            duration: clip_dur,
            source_in: RationalTime::ZERO,
        }))
        .unwrap();

    // Negative: 1-tick overlap before c1.end MUST be rejected.
    let one_tick = RationalTime::new(1, 30_000).unwrap();
    let overlapping_start = clip_dur.checked_sub(one_tick).unwrap();
    assert!(matches!(
        engine.execute(TimelineCommand::AddClip(Clip {
            id: "c_overlap".into(),
            track_id: "v1".into(),
            asset_ref: "media://overlap.mp4".into(),
            start: overlapping_start,
            duration: clip_dur,
            source_in: RationalTime::ZERO,
        })),
        Err(ApiError::InvariantViolation(_))
    ));

    // Positive: Exact abutting clip (start == c1.end) MUST succeed.
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "c2".into(),
            track_id: "v1".into(),
            asset_ref: "media://b.mp4".into(),
            start: clip_dur,
            duration: clip_dur,
            source_in: RationalTime::ZERO,
        }))
        .unwrap();

    // Undo c2, then branch history with c3 -> Redo stack MUST be cleared.
    engine.execute(TimelineCommand::Undo).unwrap();
    assert!(!engine.snapshot().clips.contains_key("c2"));

    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "c3".into(),
            track_id: "v1".into(),
            asset_ref: "media://c.mp4".into(),
            start: clip_dur,
            duration: clip_dur,
            source_in: RationalTime::ZERO,
        }))
        .unwrap();

    assert!(matches!(
        engine.execute(TimelineCommand::Redo),
        Err(ApiError::HistoryEmpty(_))
    ));
    assert!(engine.snapshot().clips.contains_key("c3"));
    assert!(!engine.snapshot().clips.contains_key("c2"));
}

#[test]
fn split_move_trim_and_remove_preserve_ntsc_invariants_and_reject_violations() {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Video 29.97".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v2".into(),
            name: "B-Roll 29.97".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();

    let clip_dur = RationalTime::from_frames(120, 30_000, 1_001).unwrap();
    let initial_source_in = RationalTime::from_frames(10, 30_000, 1_001).unwrap();
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "main".into(),
            track_id: "v1".into(),
            asset_ref: "media://master.mp4".into(),
            start: RationalTime::ZERO,
            duration: clip_dur,
            source_in: initial_source_in,
        }))
        .unwrap();

    let pre_group_snapshot = engine.snapshot().clone();

    // Atomic AI group: SplitClip -> MoveClip (to v2) -> TrimClip -> verify invariants.
    let split_at = RationalTime::from_frames(45, 30_000, 1_001).unwrap();
    engine
        .execute(TimelineCommand::BeginGroup {
            label: "split-move-trim-turn".into(),
        })
        .unwrap();

    engine
        .execute(TimelineCommand::SplitClip {
            clip_id: "main".into(),
            at: split_at,
            new_clip_id: "main_right".into(),
        })
        .unwrap();

    let left = &engine.snapshot().clips["main"];
    let right = &engine.snapshot().clips["main_right"];
    assert_eq!(left.duration, split_at);
    assert_eq!(right.start, split_at);
    assert_eq!(left.duration.checked_add(right.duration).unwrap(), clip_dur);
    assert_eq!(
        right.source_in,
        initial_source_in.checked_add(split_at).unwrap()
    );

    // Move right-hand clip onto v2 at exact frame 60, then trim to 30 frames.
    let moved_start = RationalTime::from_frames(60, 30_000, 1_001).unwrap();
    engine
        .execute(TimelineCommand::MoveClip {
            clip_id: "main_right".into(),
            target_track_id: "v2".into(),
            new_start: moved_start,
        })
        .unwrap();

    let trimmed_dur = RationalTime::from_frames(30, 30_000, 1_001).unwrap();
    let trimmed_source_in = RationalTime::from_frames(60, 30_000, 1_001).unwrap();
    engine
        .execute(TimelineCommand::TrimClip {
            clip_id: "main_right".into(),
            new_source_in: trimmed_source_in,
            new_duration: trimmed_dur,
        })
        .unwrap();

    engine.execute(TimelineCommand::CommitGroup).unwrap();

    let moved_trimmed = &engine.snapshot().clips["main_right"];
    assert_eq!(moved_trimmed.track_id, "v2");
    assert_eq!(moved_trimmed.start, moved_start);
    assert_eq!(moved_trimmed.duration, trimmed_dur);
    assert_eq!(moved_trimmed.source_in, trimmed_source_in);

    // Negative: moving main_right back to v1 overlapping main MUST fail.
    assert!(matches!(
        engine.execute(TimelineCommand::MoveClip {
            clip_id: "main_right".into(),
            target_track_id: "v1".into(),
            new_start: RationalTime::from_frames(15, 30_000, 1_001).unwrap(),
        }),
        Err(ApiError::InvariantViolation(_))
    ));

    // Negative: trimming to zero duration MUST fail.
    assert!(matches!(
        engine.execute(TimelineCommand::TrimClip {
            clip_id: "main_right".into(),
            new_source_in: trimmed_source_in,
            new_duration: RationalTime::ZERO,
        }),
        Err(ApiError::InvariantViolation(_))
    ));

    // Negative: removing nonexistent clip MUST return NotFound.
    assert!(matches!(
        engine.execute(TimelineCommand::RemoveClip {
            clip_id: "missing_clip".into(),
        }),
        Err(ApiError::NotFound(_))
    ));

    // Positive: 1-click Undo reverts the entire atomic Split+Move+Trim group cleanly.
    engine.execute(TimelineCommand::Undo).unwrap();
    assert_eq!(engine.snapshot(), &pre_group_snapshot);

    // Positive: Redo restores it, then RemoveClip removes main_right cleanly.
    engine.execute(TimelineCommand::Redo).unwrap();
    engine
        .execute(TimelineCommand::RemoveClip {
            clip_id: "main_right".into(),
        })
        .unwrap();
    assert!(!engine.snapshot().clips.contains_key("main_right"));
}
