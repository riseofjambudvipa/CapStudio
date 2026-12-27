// SPDX-License-Identifier: Apache-2.0

//! E2E tests for M38.3 atomic music remix timeline transaction & 1-click Undo/Redo.

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_timeline::{
    MusicRemixPlanCommand, MusicRemixSegmentSpec, TimelineEngine, apply_music_remix_transaction,
};

#[test]
fn m38_3_music_remix_transaction_atomic_undo_redo() {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "a1".into(),
            name: "Music Bed".into(),
            kind: TrackKind::Audio,
        }))
        .expect("add audio track");
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "bgm_orig".into(),
            track_id: "a1".into(),
            asset_ref: "track_theme.wav".into(),
            start: RationalTime::new(0, 48_000).expect("t0"),
            duration: RationalTime::new(480_000, 48_000).expect("dur"),
            source_in: RationalTime::ZERO,
        }))
        .expect("add original music clip");

    let snap_before = engine.snapshot().clone();

    let cmd = MusicRemixPlanCommand {
        track_id: "a1".into(),
        original_clip_id: "bgm_orig".into(),
        asset_ref: "track_theme.wav".into(),
        timeline_start: RationalTime::ZERO,
        target_duration: RationalTime::new(240_000, 48_000).expect("target"),
        residual_stretch_ratio: 1.01,
        segments: vec![
            MusicRemixSegmentSpec {
                source_in: RationalTime::ZERO,
                duration: RationalTime::new(120_000, 48_000).expect("seg0"),
                crossfade_ms: 0,
            },
            MusicRemixSegmentSpec {
                source_in: RationalTime::new(360_000, 48_000).expect("in1"),
                duration: RationalTime::new(120_000, 48_000).expect("seg1"),
                crossfade_ms: 24,
            },
        ],
    };

    let receipt = apply_music_remix_transaction(&mut engine, &cmd).expect("apply remix");
    assert_eq!(receipt.created_clip_ids.len(), 2);
    assert_eq!(
        receipt.final_duration,
        RationalTime::new(240_000, 48_000).expect("final")
    );
    assert!(!engine.snapshot().clips.contains_key("bgm_orig"));
    assert!(engine.snapshot().clips.contains_key("bgm_orig_remix_000"));
    assert!(engine.snapshot().clips.contains_key("bgm_orig_remix_001"));

    // 1-click Undo restores exact original clip
    engine.execute(TimelineCommand::Undo).expect("undo remix");
    assert_eq!(engine.snapshot(), &snap_before);

    // Redo reapplies all remixed segments
    engine.execute(TimelineCommand::Redo).expect("redo remix");
    assert!(!engine.snapshot().clips.contains_key("bgm_orig"));
    assert_eq!(engine.snapshot().clips.len(), 2);
}

#[test]
fn m38_3_music_remix_rejects_excessive_residual_stretch() {
    let mut engine = TimelineEngine::new();
    let bad = MusicRemixPlanCommand {
        track_id: "a1".into(),
        original_clip_id: "bgm_orig".into(),
        asset_ref: "track_theme.wav".into(),
        timeline_start: RationalTime::ZERO,
        target_duration: RationalTime::new(240_000, 48_000).expect("target"),
        residual_stretch_ratio: 1.15,
        segments: vec![MusicRemixSegmentSpec {
            source_in: RationalTime::ZERO,
            duration: RationalTime::new(240_000, 48_000).expect("seg"),
            crossfade_ms: 20,
        }],
    };
    assert!(apply_music_remix_transaction(&mut engine, &bad).is_err());
}
