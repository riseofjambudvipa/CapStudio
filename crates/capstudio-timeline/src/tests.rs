// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Unit tests for `TimelineEngine` grouped undo/redo and overlap invariants.

use super::*;
use capstudio_api::TrackKind;

#[test]
fn atomic_ai_turn_group_undoes_and_redoes_in_one_click() {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Main Video".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();

    engine
        .execute(TimelineCommand::BeginGroup {
            label: "AI rough cut".into(),
        })
        .unwrap();
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "c1".into(),
            track_id: "v1".into(),
            asset_ref: "media://intro.mp4".into(),
            start: RationalTime::ZERO,
            duration: RationalTime::new(10, 1).unwrap(),
            source_in: RationalTime::ZERO,
        }))
        .unwrap();
    engine
        .execute(TimelineCommand::SplitClip {
            clip_id: "c1".into(),
            at: RationalTime::new(4, 1).unwrap(),
            new_clip_id: "c2".into(),
        })
        .unwrap();
    engine.execute(TimelineCommand::CommitGroup).unwrap();
    assert_eq!(engine.snapshot().clips.len(), 2);

    // Single Undo reverses the entire AI turn cleanly.
    engine.execute(TimelineCommand::Undo).unwrap();
    assert_eq!(engine.snapshot().clips.len(), 0);

    // Single Redo restores both split clips identically.
    engine.execute(TimelineCommand::Redo).unwrap();
    assert_eq!(engine.snapshot().clips.len(), 2);
    assert_eq!(
        engine.snapshot().clips["c2"].source_in,
        RationalTime::new(4, 1).unwrap()
    );
}

#[test]
fn rejects_overlapping_clips_on_same_track() {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Video".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "c1".into(),
            track_id: "v1".into(),
            asset_ref: "media://a.mp4".into(),
            start: RationalTime::ZERO,
            duration: RationalTime::new(5, 1).unwrap(),
            source_in: RationalTime::ZERO,
        }))
        .unwrap();
    let err = engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "c2".into(),
            track_id: "v1".into(),
            asset_ref: "media://b.mp4".into(),
            start: RationalTime::new(3, 1).unwrap(),
            duration: RationalTime::new(4, 1).unwrap(),
            source_in: RationalTime::ZERO,
        }))
        .unwrap_err();
    assert!(matches!(err, ApiError::InvariantViolation(_)));
}
