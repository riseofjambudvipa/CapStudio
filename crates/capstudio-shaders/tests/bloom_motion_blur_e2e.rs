// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M27.1 physical anamorphic bloom, soft-knee threshold glow,
//! and directional shutter motion blur.

use capstudio_shaders::{
    BloomMotionBlurConfig, ShaderError, apply_bloom_motion_blur_rgba8,
    bloom_motion_blur_math::{build_gaussian_kernel_1d, extract_bright_soft_knee},
    validate_bloom_motion_blur_wgsl,
};

fn pixel_rgb_luma(buf: &[u8], width: u32, x: u32, y: u32) -> f32 {
    let idx = ((y * width + x) * 4) as usize;
    0.2126 * f32::from(buf[idx]) + 0.7152 * f32::from(buf[idx + 1]) + 0.0722 * f32::from(buf[idx + 2])
}

#[test]
fn wgsl_shader_passes_strict_naga_validation() {
    validate_bloom_motion_blur_wgsl().expect("bloom_motion_blur.wgsl must validate cleanly");
}

#[test]
fn identity_fast_path_is_zero_lsb_exact_and_preserves_alpha() {
    let width = 8_u32;
    let height = 8_u32;
    let mut src = Vec::with_capacity((width * height * 4) as usize);
    for i in 0..(width * height) {
        src.push(((i * 37) % 256) as u8);
        src.push(((i * 73) % 256) as u8);
        src.push(((i * 19) % 256) as u8);
        src.push(((i * 11) % 256) as u8);
    }

    let cfg = BloomMotionBlurConfig::default();
    let (out, report) = apply_bloom_motion_blur_rgba8(&src, width, height, &cfg)
        .expect("identity fast path succeeds");
    assert!(report.identity_bypass);
    assert!(!report.bloom_applied);
    assert!(!report.motion_blur_applied);
    assert_eq!(out, src, "identity path must be bit-for-bit identical");
}

#[test]
fn anamorphic_bloom_spreads_bright_impulse_wider_horizontally_than_vertically() {
    let width = 65_u32;
    let height = 65_u32;
    let cx = 32_u32;
    let cy = 32_u32;
    let mut src = vec![0_u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            src[idx + 3] = 173; // non-opaque alpha to verify preservation
        }
    }
    let center = ((cy * width + cx) * 4) as usize;
    src[center] = 255;
    src[center + 1] = 255;
    src[center + 2] = 255;

    let cfg = BloomMotionBlurConfig {
        threshold: 0.2,
        knee: 0.1,
        bloom_radius_px: 6,
        anamorphic_ratio: 4.0,
        bloom_intensity: 3.0,
        tint_rgb: [1.0, 1.0, 1.0],
        shutter_length_px: 0.0,
        shutter_angle_rad: 0.0,
        shutter_samples: 1,
    };

    let (out, report) =
        apply_bloom_motion_blur_rgba8(&src, width, height, &cfg).expect("anamorphic bloom");
    assert!(!report.identity_bypass);
    assert!(report.bloom_applied);
    assert!(!report.motion_blur_applied);
    assert_eq!(report.bright_pixel_count, 1);
    assert!(report.peak_bloom_luma > 0.0);

    // Measure horizontal vs vertical spatial spread (far-field energy beyond vertical radius
    // and weighted second-moment variance around the bright impulse).
    let horiz_far: f32 = (7..=24_u32)
        .map(|d| pixel_rgb_luma(&out, width, cx + d, cy) + pixel_rgb_luma(&out, width, cx - d, cy))
        .sum();
    let vert_far: f32 = (7..=24_u32)
        .map(|d| pixel_rgb_luma(&out, width, cx, cy + d) + pixel_rgb_luma(&out, width, cx, cy - d))
        .sum();
    assert!(
        horiz_far > 50.0 && vert_far == 0.0,
        "expected far-field anamorphic streak horizontally ({horiz_far:.2}) with zero vertical bleed ({vert_far:.2})"
    );
    let horiz_var: f32 = (1..=24_u32)
        .map(|d| {
            let d2 = (d * d) as f32;
            d2 * (pixel_rgb_luma(&out, width, cx + d, cy) + pixel_rgb_luma(&out, width, cx - d, cy))
        })
        .sum();
    let vert_var: f32 = (1..=24_u32)
        .map(|d| {
            let d2 = (d * d) as f32;
            d2 * (pixel_rgb_luma(&out, width, cx, cy + d) + pixel_rgb_luma(&out, width, cx, cy - d))
        })
        .sum();
    assert!(
        horiz_var > vert_var * 8.0,
        "expected horizontal spread variance ({horiz_var:.2}) >> vertical ({vert_var:.2})"
    );

    // Alpha preserved identically across every pixel.
    for i in (3..out.len()).step_by(4) {
        assert_eq!(out[i], 173);
    }
}

#[test]
fn soft_knee_threshold_leaves_dark_pixels_untouched() {
    let width = 16_u32;
    let height = 16_u32;
    let mut src = vec![0_u8; (width * height * 4) as usize];
    for px in src.as_chunks_mut::<4>().0 {
        px[0] = 40; // linear ~0.021, well below threshold - knee
        px[1] = 40;
        px[2] = 40;
        px[3] = 255;
    }

    let cfg = BloomMotionBlurConfig {
        threshold: 0.5,
        knee: 0.1,
        bloom_radius_px: 4,
        anamorphic_ratio: 2.0,
        bloom_intensity: 2.5,
        tint_rgb: [1.0, 0.8, 0.6],
        shutter_length_px: 0.0,
        shutter_angle_rad: 0.0,
        shutter_samples: 1,
    };

    let (out, report) =
        apply_bloom_motion_blur_rgba8(&src, width, height, &cfg).expect("dark frame bloom");
    assert_eq!(report.bright_pixel_count, 0);
    assert_eq!(report.peak_bloom_luma, 0.0);
    assert_eq!(out, src, "dark pixels below threshold-knee must remain unchanged");

    // Verify smooth C^1 monotonic response inside the knee window.
    let below = extract_bright_soft_knee([0.39, 0.39, 0.39], 0.5, 0.1);
    let mid = extract_bright_soft_knee([0.50, 0.50, 0.50], 0.5, 0.1);
    let above = extract_bright_soft_knee([0.80, 0.80, 0.80], 0.5, 0.1);
    assert_eq!(below, [0.0, 0.0, 0.0]);
    assert!(mid[0] > 0.0 && mid[0] < above[0]);

    // Verify Gaussian kernel unit energy.
    let k = build_gaussian_kernel_1d(8);
    assert_eq!(k.len(), 17);
    let sum: f32 = k.iter().sum();
    assert!((sum - 1.0).abs() < 1e-5, "kernel sum={sum} must equal 1.0");
}

#[test]
fn directional_shutter_blur_smears_along_requested_angle() {
    let width = 33_u32;
    let height = 33_u32;
    let cx = 16_u32;
    let cy = 16_u32;
    let mut src = vec![0_u8; (width * height * 4) as usize];
    for px in src.as_chunks_mut::<4>().0 {
        px[3] = 200;
    }
    let idx = ((cy * width + cx) * 4) as usize;
    src[idx] = 255;
    src[idx + 1] = 255;
    src[idx + 2] = 255;

    let cfg = BloomMotionBlurConfig {
        threshold: 1.0,
        knee: 0.0,
        bloom_radius_px: 0,
        anamorphic_ratio: 1.0,
        bloom_intensity: 0.0,
        tint_rgb: [1.0, 1.0, 1.0],
        shutter_length_px: 12.0,
        shutter_angle_rad: 0.0, // purely horizontal
        shutter_samples: 13,
    };

    let (out, report) =
        apply_bloom_motion_blur_rgba8(&src, width, height, &cfg).expect("horizontal shutter blur");
    assert!(report.motion_blur_applied);
    assert!(!report.bloom_applied);

    // Along X within half-length should be illuminated; off-axis Y should stay zero.
    assert!(pixel_rgb_luma(&out, width, cx + 4, cy) > 20.0);
    assert!(pixel_rgb_luma(&out, width, cx - 4, cy) > 20.0);
    assert_eq!(pixel_rgb_luma(&out, width, cx, cy + 4), 0.0);
    assert_eq!(pixel_rgb_luma(&out, width, cx, cy - 4), 0.0);
    for i in (3..out.len()).step_by(4) {
        assert_eq!(out[i], 200);
    }
}

#[test]
fn fail_closed_validation_rejects_nan_out_of_bounds_and_buffer_mismatch() {
    let valid_buf = vec![0_u8; 4 * 4 * 4];
    let bad_nan = BloomMotionBlurConfig {
        threshold: f32::NAN,
        ..BloomMotionBlurConfig::default()
    };
    assert!(matches!(
        apply_bloom_motion_blur_rgba8(&valid_buf, 4, 4, &bad_nan),
        Err(ShaderError::InvalidUniform { field: "threshold", .. })
    ));

    let bad_ratio = BloomMotionBlurConfig {
        anamorphic_ratio: 0.5,
        ..BloomMotionBlurConfig::default()
    };
    assert!(matches!(
        apply_bloom_motion_blur_rgba8(&valid_buf, 4, 4, &bad_ratio),
        Err(ShaderError::InvalidUniform { field: "anamorphic_ratio", .. })
    ));

    let bad_samples = BloomMotionBlurConfig {
        shutter_samples: 0,
        ..BloomMotionBlurConfig::default()
    };
    assert!(matches!(
        apply_bloom_motion_blur_rgba8(&valid_buf, 4, 4, &bad_samples),
        Err(ShaderError::InvalidUniform { field: "shutter_samples", .. })
    ));

    assert!(matches!(
        apply_bloom_motion_blur_rgba8(&valid_buf[..10], 4, 4, &BloomMotionBlurConfig::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_bloom_motion_blur_rgba8(&valid_buf, 0, 4, &BloomMotionBlurConfig::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
