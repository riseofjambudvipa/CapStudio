// SPDX-License-Identifier: Apache-2.0

use capstudio_api::{Clip, RationalTime, Track, TrackKind};
use capstudio_timeline::{
    ChildCompoundRef, CompoundClipDef, CompoundClipError, CompoundRegistry, MAX_NEST_DEPTH,
};

fn rt(num: i64, den: i64) -> RationalTime {
    RationalTime::new(num, den).expect("valid rational time")
}

fn ntsc(frames: i64) -> RationalTime {
    RationalTime::from_frames(frames, 30_000, 1_001).expect("valid NTSC time")
}

fn video_track(id: &str) -> Track {
    Track {
        id: id.to_owned(),
        name: id.to_owned(),
        kind: TrackKind::Video,
    }
}

fn make_clip(id: &str, track_id: &str, start: RationalTime, dur: RationalTime, src_in: RationalTime) -> Clip {
    Clip {
        id: id.to_owned(),
        track_id: track_id.to_owned(),
        asset_ref: format!("asset://{id}"),
        start,
        duration: dur,
        source_in: src_in,
    }
}

#[test]
fn three_level_nested_flatten_with_nonzero_outer_in_and_exact_ntsc_conservation() {
    let mut reg = CompoundRegistry::new();

    // Level 3 (innermost): two back-to-back 100-frame NTSC clips (total 200 frames).
    reg.register(CompoundClipDef {
        id: "leaf".into(),
        label: "Leaf Sequence".into(),
        internal_tracks: vec![video_track("v1")],
        internal_clips: vec![
            make_clip("c_a", "v1", ntsc(0), ntsc(100), ntsc(10)),
            make_clip("c_b", "v1", ntsc(100), ntsc(100), ntsc(20)),
        ],
        child_compound_refs: vec![],
    })
    .expect("register leaf");

    // Level 2 (mid): places "leaf" at local 30 frames with source_in 20 frames, duration 150 frames.
    // Effective local coverage of leaf: frames [20, 170).
    // Also includes a direct clip c_mid on v2 covering [0, 200).
    reg.register(CompoundClipDef {
        id: "mid".into(),
        label: "Mid Sequence".into(),
        internal_tracks: vec![video_track("v1"), video_track("v2")],
        internal_clips: vec![make_clip("c_mid", "v2", ntsc(0), ntsc(200), ntsc(0))],
        child_compound_refs: vec![ChildCompoundRef {
            id: "ref_leaf".into(),
            compound_id: "leaf".into(),
            track_id: "v1".into(),
            start: ntsc(30),
            source_in: ntsc(20),
            duration: ntsc(150),
        }],
    })
    .expect("register mid");

    // Level 1 (root): places "mid" at local 10 frames with source_in 5 frames, duration 140 frames.
    reg.register(CompoundClipDef {
        id: "root".into(),
        label: "Root Sequence".into(),
        internal_tracks: vec![video_track("v1")],
        internal_clips: vec![],
        child_compound_refs: vec![ChildCompoundRef {
            id: "ref_mid".into(),
            compound_id: "mid".into(),
            track_id: "v1".into(),
            start: ntsc(10),
            source_in: ntsc(5),
            duration: ntsc(140),
        }],
    })
    .expect("register root");

    assert_eq!(reg.compute_compound_duration("leaf").expect("dur"), ntsc(200));
    assert_eq!(reg.compute_compound_duration("mid").expect("dur"), ntsc(200));
    assert_eq!(reg.compute_compound_duration("root").expect("dur"), ntsc(150));

    // Flatten root starting at outer_start=50, trimmed outer_in=45, outer_duration=80.
    // Root window: [45, 125). Overlap with ref_mid [10, 150) is [45, 125).
    // Child mid trim_left = 45 - 10 = 35 -> mid window_in = 5 + 35 = 40, window_dur = 80 -> mid [40, 120).
    // For c_mid [0, 200): overlap [40, 120) -> timeline_start=50, source_in=40, dur=80.
    // For ref_leaf [30, 180): overlap [40, 120) -> trim_left=10 -> leaf window_in = 20+10 = 30, dur=80 -> leaf [30, 110).
    // For c_a [0, 100): overlap [30, 100) -> timeline_start=50, source_in=10+30=40, dur=70.
    // For c_b [100, 200): overlap [100, 110) -> timeline_start=50+70=120, source_in=20+0=20, dur=10.
    let flat = reg
        .flatten_compound_instance("root", ntsc(50), ntsc(45), ntsc(80))
        .expect("flatten succeeds");

    assert_eq!(flat.len(), 3);

    let mid_inst = flat
        .iter()
        .find(|i| i.source_clip_id == "c_mid")
        .expect("c_mid present");
    assert_eq!(mid_inst.compound_path, vec!["root", "mid"]);
    assert_eq!(mid_inst.timeline_start, ntsc(50));
    assert_eq!(mid_inst.source_in, ntsc(40));
    assert_eq!(mid_inst.duration, ntsc(80));
    assert_eq!(mid_inst.effective_track_id, "root/mid:v2");

    let ca = flat
        .iter()
        .find(|i| i.source_clip_id == "c_a")
        .expect("c_a present");
    assert_eq!(ca.compound_path, vec!["root", "mid", "leaf"]);
    assert_eq!(ca.timeline_start, ntsc(50));
    assert_eq!(ca.source_in, ntsc(40));
    assert_eq!(ca.duration, ntsc(70));
    assert_eq!(ca.effective_track_id, "root/mid/leaf:v1");

    let cb = flat
        .iter()
        .find(|i| i.source_clip_id == "c_b")
        .expect("c_b present");
    assert_eq!(cb.compound_path, vec!["root", "mid", "leaf"]);
    assert_eq!(cb.timeline_start, ntsc(120));
    assert_eq!(cb.source_in, ntsc(20));
    assert_eq!(cb.duration, ntsc(10));

    // Exact rational duration conservation on the leaf track: 70 + 10 == 80 frames (zero drift).
    let leaf_total = ca.duration.checked_add(cb.duration).expect("add");
    assert_eq!(leaf_total, ntsc(80));
}

#[test]
fn rejects_cycles_a_to_b_to_a() {
    let mut reg = CompoundRegistry::new();
    reg.register(CompoundClipDef {
        id: "A".into(),
        label: "A".into(),
        internal_tracks: vec![],
        internal_clips: vec![],
        child_compound_refs: vec![ChildCompoundRef {
            id: "a_to_b".into(),
            compound_id: "B".into(),
            track_id: "v1".into(),
            start: rt(0, 1),
            source_in: rt(0, 1),
            duration: rt(5, 1),
        }],
    })
    .expect("reg A");
    reg.register(CompoundClipDef {
        id: "B".into(),
        label: "B".into(),
        internal_tracks: vec![],
        internal_clips: vec![],
        child_compound_refs: vec![ChildCompoundRef {
            id: "b_to_a".into(),
            compound_id: "A".into(),
            track_id: "v1".into(),
            start: rt(0, 1),
            source_in: rt(0, 1),
            duration: rt(5, 1),
        }],
    })
    .expect("reg B");

    let err = reg.validate_acyclic("A").expect_err("must reject cycle");
    assert!(matches!(err, CompoundClipError::CycleDetected { ref path } if path == &["A", "B", "A"]));
    assert!(matches!(
        reg.flatten_compound_instance("A", rt(0, 1), rt(0, 1), rt(5, 1)),
        Err(CompoundClipError::CycleDetected { .. })
    ));
}

#[test]
fn rejects_depth_exceeding_max_nest_depth_and_allows_exact_limit() {
    let mut reg = CompoundRegistry::new();
    // Chain of MAX_NEST_DEPTH (8) nodes: n0 -> n1 -> ... -> n7 (valid).
    for i in 0..MAX_NEST_DEPTH {
        let child_refs = if i + 1 < MAX_NEST_DEPTH {
            vec![ChildCompoundRef {
                id: format!("r{i}"),
                compound_id: format!("n{}", i + 1),
                track_id: "v1".into(),
                start: rt(0, 1),
                source_in: rt(0, 1),
                duration: rt(1, 1),
            }]
        } else {
            vec![]
        };
        reg.register(CompoundClipDef {
            id: format!("n{i}"),
            label: format!("Level {i}"),
            internal_tracks: vec![],
            internal_clips: vec![],
            child_compound_refs: child_refs,
        })
        .expect("reg node");
    }
    assert!(reg.validate_acyclic("n0").is_ok());

    // Add level 9 (n7 -> n8): must fail with MaxDepthExceeded.
    reg.register(CompoundClipDef {
        id: "n8".into(),
        label: "Level 8".into(),
        internal_tracks: vec![],
        internal_clips: vec![],
        child_compound_refs: vec![],
    })
    .expect("reg n8");
    reg.register(CompoundClipDef {
        id: "n7".into(),
        label: "Level 7".into(),
        internal_tracks: vec![],
        internal_clips: vec![],
        child_compound_refs: vec![ChildCompoundRef {
            id: "r7".into(),
            compound_id: "n8".into(),
            track_id: "v1".into(),
            start: rt(0, 1),
            source_in: rt(0, 1),
            duration: rt(1, 1),
        }],
    })
    .expect("update n7");

    let err = reg.validate_acyclic("n0").expect_err("must reject depth 9");
    assert!(matches!(
        err,
        CompoundClipError::MaxDepthExceeded {
            max_depth: 8,
            depth: 9,
            ..
        }
    ));
}

#[test]
fn handles_empty_and_missing_compounds_and_invalid_ranges() {
    let mut reg = CompoundRegistry::new();
    assert!(matches!(
        reg.compute_compound_duration("missing"),
        Err(CompoundClipError::NotFound { .. })
    ));
    assert!(matches!(
        reg.flatten_compound_instance("missing", rt(0, 1), rt(0, 1), rt(1, 1)),
        Err(CompoundClipError::NotFound { .. })
    ));

    reg.register(CompoundClipDef {
        id: "empty".into(),
        label: "Empty".into(),
        internal_tracks: vec![],
        internal_clips: vec![],
        child_compound_refs: vec![],
    })
    .expect("reg empty");
    assert_eq!(
        reg.compute_compound_duration("empty").expect("empty dur"),
        RationalTime::ZERO
    );
    assert!(reg
        .flatten_compound_instance("empty", rt(0, 1), rt(0, 1), rt(10, 1))
        .expect("empty flat")
        .is_empty());

    assert!(matches!(
        reg.flatten_compound_instance("empty", rt(-1, 1), rt(0, 1), rt(1, 1)),
        Err(CompoundClipError::InvalidRange { .. })
    ));
    assert!(matches!(
        reg.flatten_compound_instance("empty", rt(0, 1), rt(0, 1), rt(0, 1)),
        Err(CompoundClipError::InvalidRange { .. })
    ));
}
