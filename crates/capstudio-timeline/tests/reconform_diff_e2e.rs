// SPDX-License-Identifier: Apache-2.0

//! E2E tests for M24.4 Myers `O((N+M)D)` Picture-Lock Reconform Diff Engine.

use capstudio_api::RationalTime;
use capstudio_timeline::reconform_diff::{
    ReconformClip, ReconformConfig, ReconformDeltaKind, ReconformError, compute_reconform_diff,
};

#[allow(clippy::too_many_arguments)]
fn clip(
    id: &str,
    src: &str,
    track: &str,
    src_in: i64,
    src_out: i64,
    tl_in: i64,
    tl_out: i64,
    speed: f64,
) -> ReconformClip {
    ReconformClip {
        clip_id: id.to_string(),
        source_id: src.to_string(),
        track: track.to_string(),
        src_in,
        src_out,
        timeline_in: tl_in,
        timeline_out: tl_out,
        speed_ratio: speed,
    }
}

#[test]
fn identical_timelines_have_zero_myers_distance_and_exact_conservation() {
    let old = vec![
        clip("c1", "A001", "V1", 0, 100, 0, 100, 1.0),
        clip("c2", "A002", "V1", 50, 170, 100, 220, 1.0),
    ];
    let rep = compute_reconform_diff(&old, &old, &ReconformConfig::default()).expect("diff");
    assert_eq!(rep.myers_distance, 0);
    assert_eq!(rep.old_duration, 220);
    assert_eq!(rep.new_duration, 220);
    assert_eq!(rep.net_frame_delta, 0);
    assert!(rep.frame_conservation_ok);
    assert!(
        rep.events
            .iter()
            .all(|e| e.kind == ReconformDeltaKind::Unchanged)
    );
}

#[test]
fn classifies_all_seven_turnover_delta_kinds_with_exact_frame_conservation() {
    let old = vec![
        clip("c1", "S1", "V1", 0, 100, 0, 100, 1.0),    // Unchanged
        clip("c2", "S2", "V1", 0, 100, 100, 200, 1.0),  // TrimIn (+20 head trim => dur 80)
        clip("c3", "S3", "V1", 0, 100, 200, 300, 1.0),  // TrimOut (-30 tail trim => dur 70)
        clip("c4", "S4", "V1", 0, 60, 300, 360, 1.0),   // Move to V2 @ 400..460
        clip("c5", "S5", "V1", 0, 100, 360, 460, 1.0),  // SpeedChange 2.0x => dur 50
        clip("c6", "S6", "V1", 0, 40, 460, 500, 1.0),   // Delete
    ];
    let new = vec![
        clip("c1", "S1", "V1", 0, 100, 0, 100, 1.0),
        clip("c2", "S2", "V1", 20, 100, 100, 180, 1.0),
        clip("c3", "S3", "V1", 0, 70, 180, 250, 1.0),
        clip("c4", "S4", "V2", 0, 60, 400, 460, 1.0),
        clip("c5", "S5", "V1", 0, 100, 250, 300, 2.0),
        clip("c7", "S7", "V1", 10, 90, 300, 380, 1.0),  // Insert (+80)
    ];

    let rep = compute_reconform_diff(&old, &new, &ReconformConfig::default()).expect("diff");
    assert!(rep.frame_conservation_ok);
    assert_eq!(rep.old_duration + rep.net_frame_delta, rep.new_duration);

    let kinds: Vec<ReconformDeltaKind> = rep.events.iter().map(|e| e.kind).collect();
    for expected in [
        ReconformDeltaKind::Unchanged,
        ReconformDeltaKind::TrimIn,
        ReconformDeltaKind::TrimOut,
        ReconformDeltaKind::Move,
        ReconformDeltaKind::SpeedChange,
        ReconformDeltaKind::Delete,
        ReconformDeltaKind::Insert,
    ] {
        assert!(
            kinds.contains(&expected),
            "missing expected delta kind {expected:?} in {kinds:?}"
        );
    }
}

#[test]
fn shuffled_inputs_produce_deterministic_identical_reports() {
    let old = vec![
        clip("c1", "A1", "V1", 0, 48, 0, 48, 1.0),
        clip("c2", "A2", "V1", 0, 48, 48, 96, 1.0),
        clip("c3", "A3", "A1", 0, 96, 0, 96, 1.0),
    ];
    let new = vec![
        clip("c1", "A1", "V1", 0, 48, 0, 48, 1.0),
        clip("c2", "A2", "V1", 0, 72, 48, 120, 1.0),
        clip("c3", "A3", "A1", 0, 96, 0, 96, 1.0),
    ];
    let mut old_rev = old.clone();
    old_rev.reverse();
    let mut new_rev = new.clone();
    new_rev.reverse();

    let r1 = compute_reconform_diff(&old, &new, &ReconformConfig::default()).expect("r1");
    let r2 = compute_reconform_diff(&old_rev, &new_rev, &ReconformConfig::default()).expect("r2");
    assert_eq!(r1, r2);
}

#[test]
fn ntsc_rational_time_frame_conservation_has_zero_drift() {
    // 23.976 (24000/1001) exact frame durations.
    let t0 = RationalTime::from_frames(0, 24_000, 1_001).expect("t0");
    let t1 = RationalTime::from_frames(240, 24_000, 1_001).expect("t1");
    assert!(t1 > t0);

    let old = vec![clip("ntsc1", "R1", "V1", 0, 240, 0, 240, 1.0)];
    let new = vec![
        clip("ntsc1", "R1", "V1", 0, 216, 0, 216, 1.0),
        clip("ntsc2", "R2", "V1", 0, 48, 216, 264, 1.0),
    ];
    let rep = compute_reconform_diff(&old, &new, &ReconformConfig::default()).expect("ntsc diff");
    assert_eq!(rep.old_duration, 240);
    assert_eq!(rep.new_duration, 264);
    assert_eq!(rep.net_frame_delta, 24);
    assert!(rep.frame_conservation_ok);
}

#[test]
fn fail_closed_guards_reject_excessive_edit_distance_events_and_invalid_clips() {
    let old: Vec<ReconformClip> = (0..10)
        .map(|i| clip(&format!("o{i}"), &format!("SO{i}"), "V1", 0, 24, i * 24, (i + 1) * 24, 1.0))
        .collect();
    let new: Vec<ReconformClip> = (0..10)
        .map(|i| clip(&format!("n{i}"), &format!("SN{i}"), "V1", 0, 24, i * 24, (i + 1) * 24, 1.0))
        .collect();

    let strict_d = ReconformConfig {
        max_edit_distance: 4,
        ..ReconformConfig::default()
    };
    assert!(matches!(
        compute_reconform_diff(&old, &new, &strict_d),
        Err(ReconformError::EditDistanceLimitExceeded { limit: 4 })
    ));

    let strict_events = ReconformConfig {
        max_edit_distance: 64,
        max_events: 5,
        include_unchanged: true,
    };
    assert!(matches!(
        compute_reconform_diff(&old, &new, &strict_events),
        Err(ReconformError::MaxEventsExceeded { limit: 5, .. })
    ));

    let bad_clip = vec![clip("bad", "S1", "V1", 10, 10, 0, 10, 1.0)];
    assert!(matches!(
        compute_reconform_diff(&bad_clip, &[], &ReconformConfig::default()),
        Err(ReconformError::InvalidClip { .. })
    ));

    let nan_speed = vec![clip("nan", "S1", "V1", 0, 10, 0, 10, f64::NAN)];
    assert!(matches!(
        compute_reconform_diff(&nan_speed, &[], &ReconformConfig::default()),
        Err(ReconformError::InvalidClip { .. })
    ));

    // Empty timelines and zero edit-distance limit must not panic in Myers SES.
    let empty_report = compute_reconform_diff(&[], &[], &ReconformConfig::default())
        .expect("empty timelines should produce empty diff");
    assert!(empty_report.events.is_empty());
    assert_eq!(empty_report.myers_distance, 0);

    let zero_limit = ReconformConfig {
        max_edit_distance: 0,
        ..ReconformConfig::default()
    };
    let identical_zero = compute_reconform_diff(&old, &old, &zero_limit)
        .expect("identical timelines with zero edit-distance limit");
    assert_eq!(identical_zero.myers_distance, 0);
    assert!(matches!(
        compute_reconform_diff(&old, &new, &zero_limit),
        Err(ReconformError::EditDistanceLimitExceeded { limit: 0 })
    ));
}
