// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M27.2 Kalman-filtered multi-object bounding-box tracker,
//! callout anchor export, and privacy blur containment.

use capstudio_vfx::{
    BBox2D, Detection, MultiObjectTracker, MultiObjectTrackerConfig, PrivacyBlurConfig,
    PrivacyBlurMode, TrackLifecycle, VfxError, apply_privacy_blur_to_rgba8,
    export_callout_anchors,
};

fn region_luma_variance(buf: &[u8], width: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> f64 {
    let mut vals = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = ((y * width + x) * 4) as usize;
            let l = 0.2126 * f64::from(buf[idx])
                + 0.7152 * f64::from(buf[idx + 1])
                + 0.0722 * f64::from(buf[idx + 2]);
            vals.push(l);
        }
    }
    let mean = vals.iter().sum::<f64>() / vals.len() as f64;
    vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / vals.len() as f64
}

#[test]
fn constant_velocity_tracker_converges_within_two_pixels() {
    let mut tracker = MultiObjectTracker::new(MultiObjectTrackerConfig {
        min_confirm_hits: 2,
        ..MultiObjectTrackerConfig::default()
    })
    .expect("valid tracker config");

    let mut last_err = f64::INFINITY;
    let mut tid = 0_u64;
    for f in 0..25_u64 {
        let true_x = 40.0 + f as f64 * 4.0;
        let true_y = 60.0 + f as f64 * 2.0;
        let dets = vec![Detection {
            bbox: BBox2D {
                x: true_x,
                y: true_y,
                width: 30.0,
                height: 40.0,
            },
            confidence: 0.95,
            class_id: 1,
        }];
        let states = tracker.step(f, &dets, None).expect("step ok");
        assert_eq!(states.len(), 1);
        if f == 0 {
            tid = states[0].track_id;
            assert_eq!(states[0].lifecycle, TrackLifecycle::Tentative);
        } else {
            assert_eq!(states[0].track_id, tid);
            assert_eq!(states[0].lifecycle, TrackLifecycle::Confirmed);
        }
        let dx = states[0].bbox.x - true_x;
        let dy = states[0].bbox.y - true_y;
        last_err = (dx * dx + dy * dy).sqrt();
    }

    assert!(
        last_err < 2.0,
        "expected constant-velocity convergence error < 2.0 px, got {last_err:.3}"
    );
}

#[test]
fn multi_object_ids_survive_occlusion_coasting_and_export_normalized_anchors() {
    let mut tracker = MultiObjectTracker::new(MultiObjectTrackerConfig {
        max_missed_frames: 3,
        min_confirm_hits: 2,
        ..MultiObjectTrackerConfig::default()
    })
    .expect("valid tracker config");

    // Frame 0 & 1: Two distinct objects moving in opposite horizontal directions.
    let s0 = tracker
        .step(
            0,
            &[
                Detection {
                    bbox: BBox2D { x: 20.0, y: 20.0, width: 24.0, height: 24.0 },
                    confidence: 0.9,
                    class_id: 1,
                },
                Detection {
                    bbox: BBox2D { x: 140.0, y: 20.0, width: 24.0, height: 24.0 },
                    confidence: 0.9,
                    class_id: 2,
                },
            ],
            None,
        )
        .expect("frame 0");
    assert_eq!(s0.len(), 2);
    let id_a = s0[0].track_id;
    let id_b = s0[1].track_id;
    assert_ne!(id_a, id_b);

    let s1 = tracker
        .step(
            1,
            &[
                Detection {
                    bbox: BBox2D { x: 24.0, y: 20.0, width: 24.0, height: 24.0 },
                    confidence: 0.9,
                    class_id: 1,
                },
                Detection {
                    bbox: BBox2D { x: 136.0, y: 20.0, width: 24.0, height: 24.0 },
                    confidence: 0.9,
                    class_id: 2,
                },
            ],
            None,
        )
        .expect("frame 1");
    assert!(s1.iter().all(|t| t.lifecycle == TrackLifecycle::Confirmed));

    // Frame 2: Object A is occluded (missing detection); B continues.
    let s2 = tracker
        .step(
            2,
            &[Detection {
                bbox: BBox2D { x: 132.0, y: 20.0, width: 24.0, height: 24.0 },
                confidence: 0.9,
                class_id: 2,
            }],
            None,
        )
        .expect("frame 2 occlusion");
    assert_eq!(s2.len(), 2, "occluded track should coast");
    let tr_a = s2.iter().find(|t| t.track_id == id_a).expect("track A present");
    assert_eq!(tr_a.lifecycle, TrackLifecycle::Lost);
    assert_eq!(tr_a.missed_frames, 1);

    // Frame 3: Object A reappears near coasted position and keeps its ID.
    let s3 = tracker
        .step(
            3,
            &[
                Detection {
                    bbox: BBox2D { x: 32.0, y: 20.0, width: 24.0, height: 24.0 },
                    confidence: 0.92,
                    class_id: 1,
                },
                Detection {
                    bbox: BBox2D { x: 128.0, y: 20.0, width: 24.0, height: 24.0 },
                    confidence: 0.92,
                    class_id: 2,
                },
            ],
            None,
        )
        .expect("frame 3 recovery");
    assert_eq!(s3.len(), 2);
    assert!(s3.iter().any(|t| t.track_id == id_a && t.lifecycle == TrackLifecycle::Confirmed));
    assert!(s3.iter().any(|t| t.track_id == id_b && t.lifecycle == TrackLifecycle::Confirmed));

    let anchors = export_callout_anchors(&s3, 200, 100).expect("callout anchors");
    assert_eq!(anchors.len(), 2);
    for a in &anchors {
        assert!((0.0..=1.0).contains(&a.norm_cx));
        assert!((0.0..=1.0).contains(&a.norm_cy));
        assert!((0.0..=1.0).contains(&a.norm_width));
        assert!((0.0..=1.0).contains(&a.norm_height));
    }
}

#[test]
fn privacy_blur_pixelate_and_box_blur_are_contained_and_cut_variance() {
    let width = 48_u32;
    let height = 48_u32;
    let mut base = vec![0_u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let checker = if (x + y) % 2 == 0 { 240_u8 } else { 16_u8 };
            base[idx] = checker;
            base[idx + 1] = checker;
            base[idx + 2] = checker;
            base[idx + 3] = 255;
        }
    }

    let box_roi = BBox2D { x: 12.0, y: 12.0, width: 24.0, height: 24.0 };
    let var_before = region_luma_variance(&base, width, 12, 12, 36, 36);

    for mode in [
        PrivacyBlurMode::Pixelate { block_size_px: 8 },
        PrivacyBlurMode::BoxBlur { radius_px: 4 },
    ] {
        let mut frame = base.clone();
        let touched = apply_privacy_blur_to_rgba8(
            &mut frame,
            width,
            height,
            &[box_roi],
            &PrivacyBlurConfig { mode, feather_px: 0, strength: 1.0 },
        )
        .expect("privacy blur succeeds");
        assert_eq!(touched, 24 * 24);

        // Pixels strictly outside the box must be 100% untouched.
        for y in 0..height {
            for x in 0..width {
                if (12..36).contains(&x) && (12..36).contains(&y) {
                    continue;
                }
                let idx = ((y * width + x) * 4) as usize;
                assert_eq!(&frame[idx..idx + 4], &base[idx..idx + 4]);
            }
        }

        let var_after = region_luma_variance(&frame, width, 12, 12, 36, 36);
        assert!(
            var_after < var_before * 0.20,
            "mode={mode:?}: expected >80% variance drop (before={var_before:.2}, after={var_after:.2})"
        );
    }
}

#[test]
fn tracker_and_privacy_blur_fail_closed_on_invalid_inputs() {
    assert!(matches!(
        MultiObjectTracker::new(MultiObjectTrackerConfig {
            iou_threshold: 1.5,
            ..MultiObjectTrackerConfig::default()
        }),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        MultiObjectTracker::new(MultiObjectTrackerConfig {
            measurement_noise: 0.0,
            ..MultiObjectTrackerConfig::default()
        }),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        export_callout_anchors(&[], 0, 100),
        Err(VfxError::InvalidConfig { .. })
    ));

    let mut small = vec![0_u8; 8 * 8 * 4];
    assert!(matches!(
        apply_privacy_blur_to_rgba8(
            &mut small,
            8,
            8,
            &[BBox2D { x: 0.0, y: 0.0, width: 4.0, height: 4.0 }],
            &PrivacyBlurConfig {
                mode: PrivacyBlurMode::Pixelate { block_size_px: 0 },
                feather_px: 0,
                strength: 1.0,
            }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
}
