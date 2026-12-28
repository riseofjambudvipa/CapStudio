// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 39.1 rolling-shutter rectification and adaptive crop solving.

use capstudio_vfx::{
    rectify_rolling_shutter_scanlines, solve_adaptive_crop_margin, warp_rgba8_with_bypass,
    AffineTransform2D, RollingShutterConfig, ROLLING_SHUTTER_BLOCKS,
};

#[test]
fn bypass_returns_bit_exact_frame_and_zero_zoom() {
    let width = 32_u32;
    let height = 24_u32;
    let src: Vec<u8> = (0..(width * height * 4) as usize)
        .map(|i| ((i * 37 + 13) % 256) as u8)
        .collect();

    let out = warp_rgba8_with_bypass(&src, width, height, 20.0, true).expect("bypass warp");
    assert_eq!(out, src, "bypass must be bit-exact 0-LSB");

    let cfg = RollingShutterConfig {
        bypass: true,
        ..RollingShutterConfig::default()
    };
    let skews = vec![20.0; height as usize];
    let transforms = vec![AffineTransform2D {
        dx: 20.0,
        dy: 0.0,
        ..AffineTransform2D::identity()
    }];
    let res = rectify_rolling_shutter_scanlines(width, height, &skews, &transforms, &cfg)
        .expect("bypass rectify");
    assert!(res.bypassed);
    assert_eq!(res.crop_solution.applied_zoom, 1.0);
    assert_eq!(res.max_residual_tilt_px, 0.0);
}

#[test]
fn rectifies_20px_synthetic_rolling_shutter_shear_within_quarter_pixel() {
    let width = 1280_u32;
    let height = 720_u32;
    let observed_row_skews: Vec<f64> = (0..height)
        .map(|y| 20.0 * (f64::from(y) / f64::from(height - 1)))
        .collect();
    let cfg = RollingShutterConfig::default();
    assert_eq!(cfg.block_count, ROLLING_SHUTTER_BLOCKS);

    let res = rectify_rolling_shutter_scanlines(
        width,
        height,
        &observed_row_skews,
        &[AffineTransform2D::identity()],
        &cfg,
    )
    .expect("rectify 20px shear");

    assert!(!res.bypassed);
    assert_eq!(res.block_skews_px.len(), ROLLING_SHUTTER_BLOCKS);
    assert!(
        res.max_residual_tilt_px <= 0.25,
        "expected residual tilt <= 0.25 px, got {}",
        res.max_residual_tilt_px
    );

    // Non-bypass warp should actually shift pixels across rows.
    let w = 64_u32;
    let h = 32_u32;
    let mut src = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        let x = 32_u32;
        let idx = ((y * w + x) * 4) as usize;
        src[idx] = 255;
        src[idx + 3] = 255;
    }
    let warped = warp_rgba8_with_bypass(&src, w, h, 20.0, false).expect("shear warp");
    assert_ne!(warped, src);
}

#[test]
fn adaptive_crop_margin_handles_20px_excursion_and_inpaint_fail_closed() {
    let width = 1920_u32;
    let height = 1080_u32;
    let transforms = vec![
        AffineTransform2D {
            dx: 20.0,
            dy: 0.0,
            ..AffineTransform2D::identity()
        },
        AffineTransform2D {
            dx: -20.0,
            dy: 0.0,
            ..AffineTransform2D::identity()
        },
    ];

    let sol = solve_adaptive_crop_margin(width, height, &transforms, 1.25)
        .expect("adaptive crop for +-20px");
    let expected_zoom = 960.0 / 940.0;
    assert!((sol.required_zoom - expected_zoom).abs() < 1e-6);
    assert!((sol.applied_zoom - expected_zoom).abs() < 1e-6);
    assert!(!sol.requires_border_inpaint);
    assert!((sol.max_out_of_bounds_px - 20.0).abs() < 1e-6);

    // Force max_zoom below required zoom to verify border-inpaint trigger.
    let clamped = solve_adaptive_crop_margin(width, height, &transforms, 1.01)
        .expect("clamped crop triggers inpaint");
    assert!(clamped.requires_border_inpaint);
    assert_eq!(clamped.applied_zoom, 1.01);
    assert!(clamped.required_zoom > clamped.applied_zoom);
}
