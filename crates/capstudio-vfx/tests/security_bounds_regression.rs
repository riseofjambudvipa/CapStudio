// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_vfx::{
    EyeLandmarkRoi, GazeMlsConfig, GazePoint2D, RollingShutterConfig, RotoMaskMetrics,
    RotoMaskResult, apply_gaze_mls_warp_rgba8, apply_roto_mask_to_rgba8,
    rectify_rolling_shutter_scanlines,
};

#[test]
fn rolling_shutter_rejects_excessive_block_count_and_accepts_valid() {
    let bad = RollingShutterConfig {
        block_count: 100_000,
        bypass: true,
        ..RollingShutterConfig::default()
    };
    assert!(rectify_rolling_shutter_scanlines(64, 64, &[], &[], &bad).is_err());

    let ok = RollingShutterConfig {
        block_count: 10,
        bypass: false,
        ..RollingShutterConfig::default()
    };
    let res = rectify_rolling_shutter_scanlines(64, 64, &[0.5, 1.0, 1.5], &[], &ok);
    assert!(res.is_ok());
}

#[test]
fn gaze_mls_rejects_non_finite_iris_center_and_accepts_valid() {
    let frame = vec![128_u8; 32 * 32 * 4];
    let bad_roi = EyeLandmarkRoi {
        inner_corner: GazePoint2D { x: 8.0, y: 16.0 },
        outer_corner: GazePoint2D { x: 24.0, y: 16.0 },
        iris_center: GazePoint2D { x: f64::NAN, y: 16.0 },
        iris_radius_px: 3.0,
        openness: 1.0,
    };
    assert!(apply_gaze_mls_warp_rgba8(&frame, 32, 32, &bad_roi, &GazeMlsConfig::default()).is_err());

    let ok_roi = EyeLandmarkRoi {
        iris_center: GazePoint2D { x: 16.0, y: 16.0 },
        ..bad_roi
    };
    assert!(apply_gaze_mls_warp_rgba8(&frame, 32, 32, &ok_roi, &GazeMlsConfig::default()).is_ok());
}

#[test]
fn roto_mask_apply_rejects_overflowing_dimensions() {
    let mut rgba = vec![255_u8; 16];
    let bad_mask = RotoMaskResult {
        width: u32::MAX,
        height: u32::MAX,
        alpha: vec![1.0; 4],
        metrics: RotoMaskMetrics {
            subpath_count: 1,
            flattened_segment_count: 4,
            coverage_ratio: 1.0,
            opaque_pixel_count: 4,
            feathered_pixel_count: 0,
            transparent_pixel_count: 0,
            min_alpha: 1.0,
            max_alpha: 1.0,
        },
    };
    assert!(apply_roto_mask_to_rgba8(&mut rgba, &bad_mask).is_err());
}
