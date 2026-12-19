// SPDX-License-Identifier: Apache-2.0

use capstudio_vfx::{
    track_single_point_luma, track_two_point_similarity_luma, TrackPoint2D, TrackerConfig,
    VfxError,
};

fn stamp_target(frame: &mut [u8], width: usize, height: usize, cx: f32, cy: f32, seed: u8) {
    for dy in -9_i32..=9 {
        for dx in -9_i32..=9 {
            let (x, y) = (cx.round() as i32 + dx, cy.round() as i32 + dy);
            if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
                continue;
            }
            let gauss = (-((dx * dx + dy * dy) as f32) / 18.0).exp() * 160.0;
            let checker = if ((dx + i32::from(seed)) ^ dy) & 1 == 0 { 45.0 } else { -35.0 };
            let asym = if dx > 0 && dy >= 0 { 35.0 } else { 0.0 };
            frame[y as usize * width + x as usize] = (30.0 + gauss + checker + asym).clamp(0.0, 255.0) as u8;
        }
    }
}

#[test]
fn single_point_tracks_translating_target_accurately() {
    let (width, height) = (96_u32, 96_u32);
    let anchor = TrackPoint2D { x: 30.0, y: 32.0 };
    let owned: Vec<Vec<u8>> = (0..6_u32)
        .map(|t| {
            let mut f = vec![20_u8; (width * height) as usize];
            stamp_target(&mut f, width as usize, height as usize, anchor.x + 3.0 * t as f32, anchor.y + 2.0 * t as f32, 0);
            f
        })
        .collect();
    let refs: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
    let cfg = TrackerConfig { patch_radius_px: 7, search_radius_px: 14, min_confidence: 0.6, smoothing_alpha: 1.0 };

    let res = track_single_point_luma(&refs, width, height, anchor, cfg).expect("track ok");
    assert_eq!(res.frames.len(), 6);
    assert_eq!(res.occluded_count, 0);
    assert!(res.mean_confidence > 0.9, "mean_confidence={}", res.mean_confidence);
    for (t, f) in res.frames.iter().enumerate() {
        assert!((f.position.x - (anchor.x + 3.0 * t as f32)).abs() < 0.5);
        assert!((f.position.y - (anchor.y + 2.0 * t as f32)).abs() < 0.5);
        assert!(!f.occluded);
    }
}

#[test]
fn two_point_similarity_recovers_translation_and_scale() {
    let (width, height) = (128_u32, 96_u32);
    let anchor_a = TrackPoint2D { x: 34.0, y: 48.0 };
    let anchor_b = TrackPoint2D { x: 74.0, y: 48.0 };
    let ref_span = anchor_b.x - anchor_a.x;
    let owned: Vec<Vec<u8>> = (0..5_u32)
        .map(|t| {
            let mut f = vec![16_u8; (width * height) as usize];
            let (sx, sy, exp) = (2.0 * t as f32, 1.0 * t as f32, 2.0 * t as f32);
            stamp_target(&mut f, width as usize, height as usize, anchor_a.x + sx - exp, anchor_a.y + sy, 1);
            stamp_target(&mut f, width as usize, height as usize, anchor_b.x + sx + exp, anchor_b.y + sy, 3);
            f
        })
        .collect();
    let refs: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
    let cfg = TrackerConfig { patch_radius_px: 7, search_radius_px: 14, min_confidence: 0.6, smoothing_alpha: 1.0 };

    let res = track_two_point_similarity_luma(&refs, width, height, anchor_a, anchor_b, cfg).expect("similarity ok");
    assert_eq!(res.frames.len(), 5);
    assert_eq!(res.occluded_count, 0);
    for (t, f) in res.frames.iter().enumerate() {
        assert!((f.delta_x - 2.0 * t as f32).abs() < 0.5);
        assert!((f.delta_y - 1.0 * t as f32).abs() < 0.5);
        let expected_scale = (ref_span + 4.0 * t as f32) / ref_span;
        assert!((f.scale - expected_scale).abs() < 0.03);
        assert!(f.rotation_rad.abs() < 0.05);
    }
}

#[test]
fn occlusion_gates_blanked_frame_without_nan_or_drift() {
    let (width, height) = (96_u32, 96_u32);
    let anchor = TrackPoint2D { x: 28.0, y: 30.0 };
    let owned: Vec<Vec<u8>> = (0..6_u32)
        .map(|t| {
            let mut f = vec![15_u8; (width * height) as usize];
            if t != 3 {
                stamp_target(&mut f, width as usize, height as usize, anchor.x + 3.0 * t as f32, anchor.y + 2.0 * t as f32, 0);
            }
            f
        })
        .collect();
    let refs: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
    let cfg = TrackerConfig { patch_radius_px: 7, search_radius_px: 16, min_confidence: 0.65, smoothing_alpha: 1.0 };

    let res = track_single_point_luma(&refs, width, height, anchor, cfg).expect("track ok");
    assert!(res.frames[3].occluded);
    assert!(res.occluded_count >= 1);
    assert_eq!(res.frames[3].position, res.frames[2].position);
    for f in &res.frames {
        assert!(f.position.x.is_finite() && f.position.y.is_finite() && f.confidence.is_finite());
        assert!(f.scale.is_finite() && f.rotation_rad.is_finite());
    }
}

#[test]
fn negative_validation_rejects_invalid_inputs() {
    let (w, h) = (48_u32, 48_u32);
    let ok = vec![0_u8; (w * h) as usize];
    let bad = vec![0_u8; (w * h) as usize - 1];
    let anchor = TrackPoint2D { x: 20.0, y: 20.0 };
    let cfg = TrackerConfig::default();

    assert!(matches!(track_single_point_luma(&[ok.as_slice()], w, h, anchor, cfg), Err(VfxError::InvalidMotionTrack { .. })));
    assert!(matches!(track_single_point_luma(&[ok.as_slice(), bad.as_slice()], w, h, anchor, cfg), Err(VfxError::InvalidMotionTrack { .. })));
    assert!(matches!(track_single_point_luma(&[ok.as_slice(), ok.as_slice()], w, h, TrackPoint2D { x: 48.0, y: 10.0 }, cfg), Err(VfxError::InvalidMotionTrack { .. })));
    assert!(matches!(track_single_point_luma(&[ok.as_slice(), ok.as_slice()], w, h, anchor, TrackerConfig { patch_radius_px: 0, ..cfg }), Err(VfxError::InvalidConfig { .. })));
    assert!(matches!(track_single_point_luma(&[ok.as_slice(), ok.as_slice()], w, h, anchor, TrackerConfig { patch_radius_px: 8, search_radius_px: 4, ..cfg }), Err(VfxError::InvalidConfig { .. })));
    assert!(matches!(track_single_point_luma(&[ok.as_slice(), ok.as_slice()], w, h, anchor, TrackerConfig { min_confidence: 1.5, ..cfg }), Err(VfxError::InvalidConfig { .. })));
    assert!(matches!(track_single_point_luma(&[ok.as_slice(), ok.as_slice()], w, h, TrackPoint2D { x: f32::NAN, y: 10.0 }, cfg), Err(VfxError::InvalidMotionTrack { .. })));
}
