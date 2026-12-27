// SPDX-License-Identifier: Apache-2.0

use capstudio_code2video::{
    CameraAxisSample, CameraMotionVerdict, CanvasBox, SpeechPauseSegment, TimedTextRegion,
    align_lines_to_pauses, audit_text_region_collisions, classify_camera_motion,
    plan_resumable_frame_chunks, verify_loop_seam_continuity,
};

#[test]
fn text_region_collision_audit_catches_overlap_and_safe_zone_overflow() {
    let safe = CanvasBox {
        x: 60.0,
        y: 120.0,
        width: 960.0,
        height: 1500.0,
    };
    let clean = vec![
        TimedTextRegion {
            id: "headline".to_owned(),
            start_sec: 0.0,
            end_sec: 2.0,
            bounds: CanvasBox {
                x: 100.0,
                y: 200.0,
                width: 600.0,
                height: 100.0,
            },
        },
        TimedTextRegion {
            id: "subtitle".to_owned(),
            start_sec: 0.0,
            end_sec: 2.0,
            bounds: CanvasBox {
                x: 100.0,
                y: 400.0,
                width: 600.0,
                height: 80.0,
            },
        },
    ];
    let ok_findings = audit_text_region_collisions(2.0, safe, &clean).expect("audit clean");
    assert!(ok_findings.is_empty());

    let overlapping = vec![
        clean[0].clone(),
        TimedTextRegion {
            id: "bad_badge".to_owned(),
            start_sec: 0.5,
            end_sec: 1.5,
            bounds: CanvasBox {
                x: 150.0,
                y: 250.0,
                width: 950.0,
                height: 100.0,
            },
        },
    ];
    let bad_findings =
        audit_text_region_collisions(2.0, safe, &overlapping).expect("audit overlap");
    assert!(bad_findings.iter().any(|f| f.reason.contains("overlapping")));
    assert!(bad_findings.iter().any(|f| f.reason.contains("safe bounds")));
}

#[test]
fn loop_seam_continuity_and_4_axis_camera_classifier_with_abstention() {
    let seamless = verify_loop_seam_continuity(&[0.5, 1.0, 0.25], &[0.502, 0.999, 0.25], 0.01)
        .expect("seamless");
    assert!(seamless.seamless);

    let broken = verify_loop_seam_continuity(&[0.0, 1.0], &[0.45, 1.0], 0.02).expect("broken");
    assert!(!broken.seamless);

    let zoom_in = vec![
        CameraAxisSample {
            x_shift: 0.001,
            y_shift: 0.0,
            zoom_delta: 0.008,
            roll_deg: 0.1,
            confidence: 0.9,
        },
        CameraAxisSample {
            x_shift: 0.001,
            y_shift: 0.0,
            zoom_delta: 0.009,
            roll_deg: 0.0,
            confidence: 0.88,
        },
    ];
    assert_eq!(classify_camera_motion(&zoom_in), CameraMotionVerdict::ZoomIn);

    // Low-confidence tracking must abstain explicitly with CannotTell.
    let noisy = vec![CameraAxisSample {
        x_shift: 0.15,
        y_shift: 0.0,
        zoom_delta: 0.0,
        roll_deg: 0.0,
        confidence: 0.22,
    }];
    assert_eq!(
        classify_camera_motion(&noisy),
        CameraMotionVerdict::CannotTell
    );
}

#[test]
fn samay_pause_alignment_and_resumable_frame_chunk_planner() {
    let lines = vec![
        "Raat gehri thi.".to_owned(),
        "Darwaza khud band hua.".to_owned(),
    ];
    let segments = vec![
        SpeechPauseSegment {
            start_ms: 0,
            end_ms: 1_400,
        },
        SpeechPauseSegment {
            start_ms: 1_750,
            end_ms: 3_600,
        },
    ];
    let aligned = align_lines_to_pauses(&lines, &segments).expect("exact alignment");
    assert_eq!(aligned.len(), 2);
    assert_eq!(aligned[0].end_ms, 1_400);
    assert_eq!(aligned[1].start_ms, 1_750);

    let chunks = plan_resumable_frame_chunks(30, 150, 40, &[0, 2]).expect("chunks");
    assert_eq!(chunks.len(), 3);
    assert!(chunks[0].skipped_already_done);
    assert!(!chunks[1].skipped_already_done);
    assert_eq!((chunks[1].start_frame, chunks[1].end_frame), (70, 110));
    assert!(chunks[2].skipped_already_done);
}
