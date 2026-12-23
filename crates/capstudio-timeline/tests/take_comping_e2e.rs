// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Take-Lane Comping & Audition Engine E2E Tests (M25.4)
// Module:      crates/capstudio-timeline/tests/take_comping_e2e.rs
// Purpose:     End-to-end verification of exact integer RationalTime duration
//              conservation, zero NTSC drift across 150+ operations, automatic
//              equal-power crossfade splice hints, atomic TimelineEngine
//              Undo/Redo commit roundtrips, and fail-closed guards.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_timeline::{
    AuditionSlot, CrossfadeCurve, TakeCompError, TakeLane, TimelineEngine,
    DEFAULT_COMP_XFADE_MS, MAX_COMP_XFADE_MS, MAX_TAKES_PER_SLOT,
};

fn rt(num: i64, den: i64) -> RationalTime {
    RationalTime::new(num, den).expect("valid rational time")
}

fn ntsc_frame(frames: i64, fps_num: i64, fps_den: i64) -> RationalTime {
    RationalTime::from_frames(frames, fps_num, fps_den).expect("valid ntsc frame")
}

fn make_take(id: &str, src_in: RationalTime, src_out: RationalTime, sync: RationalTime) -> TakeLane {
    TakeLane {
        take_id: id.to_owned(),
        source_id: format!("media://{id}.wav"),
        src_in,
        src_out,
        sync_offset: sync,
        rating: 4,
        notes: format!("take {id}"),
        favorite: false,
    }
}

#[test]
fn quick_swipe_comping_conserves_exact_duration_and_coalesces() {
    let takes = vec![
        make_take("t1", rt(0, 1), rt(12, 1), rt(1, 1)),
        make_take("t2", rt(0, 1), rt(12, 1), rt(1, 1)),
        make_take("t3", rt(0, 1), rt(12, 1), rt(1, 1)),
    ];
    let mut slot = AuditionSlot::new("slot_vo_1", "a1", rt(5, 1), rt(6, 1), takes, "t1")
        .expect("valid audition slot");

    // Swipe t2 over [7, 9), then t3 over [9, 11) -> 3 contiguous segments [5,7) t1, [7,9) t2, [9,11) t3.
    slot.swipe_comp_range("t2", rt(7, 1), rt(9, 1)).expect("swipe t2");
    slot.swipe_comp_range("t3", rt(9, 1), rt(11, 1)).expect("swipe t3");
    assert_eq!(slot.segments.len(), 3);
    assert_eq!(slot.segments[0].take_id, "t1");
    assert_eq!(slot.segments[1].take_id, "t2");
    assert_eq!(slot.segments[2].take_id, "t3");

    // Verify crossfade hints at internal splices (7s and 9s) with full handle availability.
    let hints = slot.compute_crossfade_hints().expect("crossfade hints");
    assert_eq!(hints.len(), 2);
    assert_eq!(hints[0].at, rt(7, 1));
    assert_eq!(hints[0].duration_ms, DEFAULT_COMP_XFADE_MS);
    assert_eq!(hints[0].curve, CrossfadeCurve::EqualPower);
    assert_eq!(hints[0].outgoing_take_id, "t1");
    assert_eq!(hints[0].incoming_take_id, "t2");
    assert!(hints[0].handle_available_ms >= 2_000);
    assert_eq!(hints[1].at, rt(9, 1));
    assert_eq!(hints[1].outgoing_take_id, "t2");
    assert_eq!(hints[1].incoming_take_id, "t3");

    // Swipe t1 over [7, 9) -> coalesces with [5, 7) t1 into [5, 9) t1, leaving 2 segments.
    slot.swipe_comp_range("t1", rt(7, 1), rt(9, 1)).expect("coalesce t1");
    assert_eq!(slot.segments.len(), 2);
    assert_eq!(slot.segments[0].take_id, "t1");
    assert_eq!(slot.segments[0].duration, rt(4, 1));
    assert_eq!(slot.segments[1].take_id, "t3");
    assert_eq!(slot.segments[1].duration, rt(2, 1));

    // Serde JSON roundtrip preserves exact rational state.
    let json = serde_json::to_string(&slot).expect("serialize slot");
    let decoded: AuditionSlot = serde_json::from_str(&json).expect("deserialize slot");
    assert_eq!(decoded, slot);
    decoded.validate().expect("decoded slot valid");
}

#[test]
fn zero_ntsc_drift_across_150_plus_switch_and_swipe_ops() {
    for (fps_num, fps_den) in [(24_000, 1_001), (30_000, 1_001), (60_000, 1_001)] {
        let slot_start = ntsc_frame(120, fps_num, fps_den);
        let slot_dur = ntsc_frame(240, fps_num, fps_den);
        let media_end = ntsc_frame(600, fps_num, fps_den);
        let takes = vec![
            make_take("tk_a", RationalTime::ZERO, media_end, ntsc_frame(10, fps_num, fps_den)),
            make_take("tk_b", RationalTime::ZERO, media_end, ntsc_frame(15, fps_num, fps_den)),
            make_take("tk_c", RationalTime::ZERO, media_end, ntsc_frame(20, fps_num, fps_den)),
        ];
        let mut slot = AuditionSlot::new("ntsc_slot", "v1", slot_start, slot_dur, takes, "tk_a")
            .expect("valid ntsc slot");

        // 150 alternating cycle + swipe operations at exact NTSC frame boundaries.
        let ids = ["tk_a", "tk_b", "tk_c"];
        for step in 0..150_i64 {
            if step % 5 == 0 {
                let _ = slot.cycle_active_take(1).expect("cycle take");
            } else {
                let f0 = 120 + (step % 12) * 18;
                let f1 = (f0 + 24).min(360);
                let s = ntsc_frame(f0, fps_num, fps_den);
                let e = ntsc_frame(f1, fps_num, fps_den);
                slot.swipe_comp_range(ids[(step as usize) % 3], s, e)
                    .expect("ntsc swipe");
            }
            slot.validate().expect("invariants hold after each op");
        }

        let plan = slot.flatten_to_plan().expect("flatten ntsc plan");
        assert_eq!(plan.total_duration, slot_dur);
        let mut sum = RationalTime::ZERO;
        for c in &plan.clips {
            sum = sum.checked_add(c.duration).expect("sum durations");
        }
        assert_eq!(sum, slot_dur, "zero drift for {fps_num}/{fps_den}");
    }
}

#[test]
fn atomic_commit_to_timeline_engine_undo_redo_roundtrip() {
    let mut engine = TimelineEngine::default();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "a1".into(),
            name: "Dialogue".into(),
            kind: TrackKind::Audio,
        }))
        .expect("add track");

    // Existing placeholder clip on the track that will be replaced atomically.
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "placeholder_1".into(),
            track_id: "a1".into(),
            asset_ref: "media://rough.wav".into(),
            start: rt(10, 1),
            duration: rt(9, 1),
            source_in: rt(0, 1),
        }))
        .expect("add placeholder");
    let before_commit = engine.snapshot().clone();

    let takes = vec![
        make_take("take_1", rt(0, 1), rt(20, 1), rt(2, 1)),
        make_take("take_2", rt(0, 1), rt(20, 1), rt(3, 1)),
    ];
    let mut slot = AuditionSlot::new("scene_4", "a1", rt(10, 1), rt(9, 1), takes, "take_1")
        .expect("valid slot");
    slot.set_crossfade(25, CrossfadeCurve::SCurve).expect("set xfade");
    slot.swipe_comp_range("take_2", rt(13, 1), rt(16, 1)).expect("swipe middle");

    let commands = slot
        .commit_comp_to_commands(&["placeholder_1".to_owned()])
        .expect("build commands");
    for cmd in commands {
        engine.execute(cmd).expect("execute atomic comp command");
    }

    let after_commit = engine.snapshot().clone();
    assert!(!after_commit.clips.contains_key("placeholder_1"));
    assert_eq!(after_commit.clips.len(), 3);
    assert_eq!(after_commit.clips["comp_scene_4_0000"].source_in, rt(2, 1));
    assert_eq!(after_commit.clips["comp_scene_4_0001"].source_in, rt(6, 1)); // 3s offset + 3s sync
    assert_eq!(after_commit.clips["comp_scene_4_0002"].source_in, rt(8, 1)); // 6s offset + 2s sync

    // Single Undo must revert all 4 inner edits atomically.
    let undo_rcpt = engine.execute(TimelineCommand::Undo).expect("1-click undo");
    assert_eq!(engine.snapshot(), &before_commit);
    assert!(undo_rcpt.can_redo);

    // Single Redo must restore the exact flattened comp.
    engine.execute(TimelineCommand::Redo).expect("1-click redo");
    assert_eq!(engine.snapshot(), &after_commit);
}

#[test]
fn fail_closed_on_invalid_takes_ranges_handles_and_caps() {
    // 1. Empty takes rejected.
    let err = AuditionSlot::new("s", "a1", rt(0, 1), rt(2, 1), vec![], "t1").unwrap_err();
    assert_eq!(err, TakeCompError::EmptyTakes);

    // 2. Duplicate take_id rejected.
    let dup = vec![
        make_take("t1", rt(0, 1), rt(5, 1), rt(0, 1)),
        make_take("t1", rt(0, 1), rt(5, 1), rt(0, 1)),
    ];
    let err = AuditionSlot::new("s", "a1", rt(0, 1), rt(2, 1), dup, "t1").unwrap_err();
    assert_eq!(err, TakeCompError::DuplicateTakeId("t1".into()));

    // 3. Rating > 5 rejected.
    let mut bad_rate = make_take("t1", rt(0, 1), rt(5, 1), rt(0, 1));
    bad_rate.rating = 6;
    assert_eq!(
        AuditionSlot::new("s", "a1", rt(0, 1), rt(2, 1), vec![bad_rate], "t1").unwrap_err(),
        TakeCompError::InvalidRating(6)
    );

    // 4. Out-of-bounds swipe, insufficient handle, in-use removal, and crossfade cap.
    let mut slot = AuditionSlot::new(
        "s",
        "a1",
        rt(0, 1),
        rt(4, 1),
        vec![
            make_take("t1", rt(0, 1), rt(10, 1), rt(0, 1)),
            make_take("short", rt(0, 1), rt(2, 1), rt(0, 1)),
        ],
        "t1",
    )
    .expect("valid slot");

    assert!(matches!(
        slot.swipe_comp_range("t1", rt(3, 1), rt(5, 1)),
        Err(TakeCompError::InvalidRange(_))
    ));
    assert!(matches!(
        slot.swipe_comp_range("short", rt(1, 1), rt(3, 1)),
        Err(TakeCompError::InsufficientHandle { .. })
    ));
    assert_eq!(
        slot.remove_take("t1"),
        Err(TakeCompError::TakeInUse("t1".into()))
    );
    assert_eq!(
        slot.set_crossfade(MAX_COMP_XFADE_MS + 1, CrossfadeCurve::Linear),
        Err(TakeCompError::InvalidCrossfadeMs(MAX_COMP_XFADE_MS + 1))
    );

    // 5. Removing unused take succeeds; exceeding MAX_TAKES_PER_SLOT fails closed.
    let removed = slot.remove_take("short").expect("remove unused take");
    assert_eq!(removed.take_id, "short");
    for i in 2..=MAX_TAKES_PER_SLOT {
        slot.add_take(make_take(&format!("t{i}"), rt(0, 1), rt(10, 1), rt(0, 1)))
            .expect("within cap");
    }
    assert!(matches!(
        slot.add_take(make_take("overflow", rt(0, 1), rt(10, 1), rt(0, 1))),
        Err(TakeCompError::TooManyTakes { .. })
    ));
}

#[test]
fn rate_take_negative_sync_offset_and_short_segment_xfade_clamping() {
    let takes = vec![
        make_take("main", rt(0, 1), rt(10, 1), rt(0, 1)),
        // Negative sync offset (-1s): only valid for slot offsets >= 1s.
        make_take("late_pickup", rt(0, 1), rt(10, 1), rt(-1, 1)),
    ];
    let mut slot = AuditionSlot::new("vo_2", "a1", rt(0, 1), rt(4, 1), takes, "main")
        .expect("valid slot");

    // Rating update succeeds within 0..=5 and rejects > 5.
    slot.rate_take("late_pickup", 5, true, Some("crisp ending".into()))
        .expect("rate take");
    assert_eq!(slot.takes[1].rating, 5);
    assert!(slot.takes[1].favorite);
    assert_eq!(slot.takes[1].notes, "crisp ending");
    assert_eq!(
        slot.rate_take("late_pickup", 6, false, None),
        Err(TakeCompError::InvalidRating(6))
    );

    // Negative sync offset fails closed at offset 0s, but succeeds at offset >= 1s.
    assert!(matches!(
        slot.swipe_comp_range("late_pickup", rt(0, 1), rt(1, 1)),
        Err(TakeCompError::InsufficientHandle { .. })
    ));
    // Swipe a very short 10ms segment at [2.00s, 2.01s) -> crossfade clamped to 10/2 = 5ms.
    slot.set_crossfade(40, CrossfadeCurve::EqualPower).expect("set 40ms xfade");
    slot.swipe_comp_range("late_pickup", rt(200, 100), rt(201, 100))
        .expect("short swipe succeeds");
    let hints = slot.compute_crossfade_hints().expect("hints");
    assert_eq!(hints.len(), 2);
    assert_eq!(hints[0].duration_ms, 5);
    assert_eq!(hints[1].duration_ms, 5);
}
