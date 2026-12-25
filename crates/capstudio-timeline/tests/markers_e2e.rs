// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M27.4 Ripple-Linked Multi-Track Markers, Spanned Regions
//! & YouTube/Podcast Chapter Engine.

use capstudio_api::{CommandBus, RationalTime, TimelineCommand};
use capstudio_timeline::{
    MAX_MARKERS, MAX_MARKER_TEXT_BYTES, MarkerCategory, MarkerColor, MarkerCommand, MarkerStatus,
    MarkerTrack, TimelineEngine, TimelineMarker, apply_ripple_edit, execute_marker_command,
    export_chapters_csv, export_markers_edl_notes, generate_chapters,
};

fn make_marker(
    id: &str,
    position: RationalTime,
    duration: Option<RationalTime>,
    label: &str,
    category: MarkerCategory,
) -> TimelineMarker {
    TimelineMarker {
        id: id.to_owned(),
        position,
        duration,
        label: label.to_owned(),
        note: String::new(),
        color: MarkerColor::Blue,
        category,
        status: MarkerStatus::Open,
        linked_track_id: None,
        linked_clip_id: None,
    }
}

fn sec(s: i64) -> RationalTime {
    RationalTime::new(s, 1).expect("valid seconds")
}

fn ntsc(frames: i64) -> RationalTime {
    RationalTime::from_frames(frames, 30_000, 1_001).expect("valid ntsc frame")
}

#[test]
fn ripple_edits_on_ntsc_30000_1001_have_zero_drift_over_100_edits() {
    let mut track = MarkerTrack::new();
    let initial = ntsc(1_000);
    track
        .add(make_marker(
            "m1",
            initial,
            Some(ntsc(120)),
            "Scene A",
            MarkerCategory::Review,
        ))
        .expect("add marker");

    // 100 forward ripple inserts of +7 frames at 0/1, then 50 deletes of -7 frames.
    let step = ntsc(7);
    let neg_step = RationalTime::ZERO.checked_sub(step).expect("neg step");
    for _ in 0..100 {
        let rep = apply_ripple_edit(&mut track, RationalTime::ZERO, step).expect("ripple insert");
        assert_eq!(rep.shifted_count, 1);
    }
    for _ in 0..50 {
        let rep =
            apply_ripple_edit(&mut track, RationalTime::ZERO, neg_step).expect("ripple delete");
        assert_eq!(rep.shifted_count, 1);
    }

    let expected_pos = ntsc(1_000 + 50 * 7);
    let m = track.get("m1").expect("marker present");
    assert_eq!(m.position, expected_pos, "exact rational equality required");
    assert_eq!(m.duration, Some(ntsc(120)));
}

#[test]
fn ripple_delete_handles_all_six_spanned_region_overlap_cases() {
    let mut track = MarkerTrack::new();
    // Deleted window: [10s, 20s) (delta = -10s)
    let cases = [
        // 1. Entirely before [2, 8)
        ("r1_before", sec(2), Some(sec(6))),
        // 2. Straddling left edge [6, 15) -> trimmed to [6, 10)
        ("r2_left", sec(6), Some(sec(9))),
        // 3. Fully contained [12, 18) -> removed
        ("r3_inside", sec(12), Some(sec(6))),
        // 4. Spanning entire deleted range [5, 25) -> [5, 15) (dur = 10)
        ("r4_span", sec(5), Some(sec(20))),
        // 5. Straddling right edge [15, 26) -> [10, 16) (dur = 6)
        ("r5_right", sec(15), Some(sec(11))),
        // 6. Entirely after [22, 30) -> [12, 20) (dur = 8)
        ("r6_after", sec(22), Some(sec(8))),
    ];
    for (id, pos, dur) in cases {
        track
            .add(make_marker(id, pos, dur, id, MarkerCategory::VfxNote))
            .expect("add case");
    }

    let rep = apply_ripple_edit(&mut track, sec(10), sec(-10)).expect("ripple delete");
    assert_eq!(rep.unchanged_count, 1);
    assert_eq!(rep.shortened_count, 3);
    assert_eq!(rep.removed_ids, vec!["r3_inside".to_owned()]);
    assert_eq!(rep.shifted_count, 1);

    let r1 = track.get("r1_before").expect("r1");
    assert_eq!((r1.position, r1.duration), (sec(2), Some(sec(6))));

    let r2 = track.get("r2_left").expect("r2");
    assert_eq!((r2.position, r2.duration), (sec(6), Some(sec(4))));

    assert!(track.get("r3_inside").is_none());

    let r4 = track.get("r4_span").expect("r4");
    assert_eq!((r4.position, r4.duration), (sec(5), Some(sec(10))));

    let r5 = track.get("r5_right").expect("r5");
    assert_eq!((r5.position, r5.duration), (sec(10), Some(sec(6))));

    let r6 = track.get("r6_after").expect("r6");
    assert_eq!((r6.position, r6.duration), (sec(12), Some(sec(8))));
}

#[test]
fn ripple_insert_extends_straddling_region_and_shifts_following_markers() {
    let mut track = MarkerTrack::new();
    track
        .add(make_marker("before", sec(2), Some(sec(4)), "B", MarkerCategory::Review))
        .expect("before");
    track
        .add(make_marker("straddle", sec(5), Some(sec(10)), "S", MarkerCategory::Review))
        .expect("straddle");
    track
        .add(make_marker("after", sec(12), None, "A", MarkerCategory::AudioCue))
        .expect("after");

    let rep = apply_ripple_edit(&mut track, sec(10), sec(5)).expect("ripple insert");
    assert_eq!(rep.unchanged_count, 1);
    assert_eq!(rep.extended_count, 1);
    assert_eq!(rep.shifted_count, 1);

    assert_eq!(track.get("straddle").expect("s").duration, Some(sec(15)));
    assert_eq!(track.get("after").expect("a").position, sec(17));
}

#[test]
fn timeline_engine_atomic_undo_redo_for_marker_commands() {
    let mut engine = TimelineEngine::new();
    execute_marker_command(
        &mut engine,
        MarkerCommand::Add(make_marker(
            "ch0",
            sec(0),
            None,
            "Intro",
            MarkerCategory::Chapter,
        )),
    )
    .expect("add ch0");
    assert_eq!(engine.snapshot().markers.len(), 1);

    execute_marker_command(
        &mut engine,
        MarkerCommand::RippleEdit {
            edit_start: sec(0),
            delta: sec(3),
        },
    )
    .expect("ripple");
    assert_eq!(
        engine.snapshot().markers.get("ch0").expect("ch0").position,
        sec(3)
    );

    engine.execute(TimelineCommand::Undo).expect("undo ripple");
    assert_eq!(
        engine.snapshot().markers.get("ch0").expect("ch0").position,
        sec(0)
    );

    engine.execute(TimelineCommand::Undo).expect("undo add");
    assert!(engine.snapshot().markers.is_empty());

    engine.execute(TimelineCommand::Redo).expect("redo add");
    assert_eq!(engine.snapshot().markers.len(), 1);
}

#[test]
fn youtube_chapter_validation_csv_and_edl_exports() {
    let mut track = MarkerTrack::new();
    track
        .add(make_marker("c1", sec(0), None, "Intro, Welcome", MarkerCategory::Chapter))
        .expect("c1");
    track
        .add(make_marker("c2", sec(15), None, "Deep \"Dive\"", MarkerCategory::Chapter))
        .expect("c2");
    track
        .add(make_marker("c3", sec(3_665), None, "Wrap Up", MarkerCategory::Chapter))
        .expect("c3");
    // Non-chapter marker should be ignored by chapter export
    let mut note = make_marker("n1", ntsc(90), None, "Fix hum", MarkerCategory::AudioCue);
    note.note = "Check mic 2".to_owned();
    note.color = MarkerColor::Cyan;
    track.add(note).expect("n1");

    let valid = generate_chapters(&track);
    assert!(valid.valid_youtube, "issues: {:?}", valid.issues);
    assert_eq!(valid.entries.len(), 3);
    assert_eq!(valid.entries[0].formatted_timestamp, "00:00");
    assert_eq!(valid.entries[1].formatted_timestamp, "00:15");
    assert_eq!(valid.entries[2].formatted_timestamp, "01:01:05");

    let csv = export_chapters_csv(&valid);
    assert!(csv.contains("\"Intro, Welcome\""));
    assert!(csv.contains("\"Deep \"\"Dive\"\"\""));

    let edl = export_markers_edl_notes(&track, 30_000, 1_001);
    assert!(edl.contains("* LOC: 00:00:03:00 CYAN Fix hum | Check mic 2"));

    // Invalid: fewer than 3 chapters, non-zero start, < 10s spacing
    let mut bad = MarkerTrack::new();
    bad.add(make_marker("b1", sec(5), None, "Late", MarkerCategory::Chapter))
        .expect("b1");
    bad.add(make_marker("b2", sec(12), None, "Too close", MarkerCategory::Chapter))
        .expect("b2");
    let invalid = generate_chapters(&bad);
    assert!(!invalid.valid_youtube);
    assert_eq!(invalid.issues.len(), 3);
}

#[test]
fn enforces_max_markers_and_max_text_bytes_limits() {
    let mut track = MarkerTrack::new();
    let long_label = "x".repeat(MAX_MARKER_TEXT_BYTES + 1);
    assert!(
        track
            .add(make_marker("bad_text", sec(0), None, &long_label, MarkerCategory::Todo))
            .is_err()
    );

    for i in 0..MAX_MARKERS {
        track
            .add(make_marker(
                &format!("m{i:04}"),
                sec(i as i64),
                None,
                "ok",
                MarkerCategory::Todo,
            ))
            .expect("fill to limit");
    }
    assert!(
        track
            .add(make_marker("overflow", sec(9999), None, "no", MarkerCategory::Todo))
            .is_err()
    );
}
