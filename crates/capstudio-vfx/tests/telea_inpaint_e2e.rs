// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for M26.2 Telea FMM inpainting.

use capstudio_vfx::{
    inpaint_inside_roto_mask_rgba8, inpaint_telea_rgba8, rasterize_roto_mask, RotoMaskConfig,
    RotoSubpath, RotoTransform, RotoVertex, TeleaInpaintConfig, VfxError, MAX_EPSILON_RADIUS,
    MAX_MASK_DILATE_PX,
};

fn compute_psnr_rgb(a: &[u8], b: &[u8], mask: &[f32], thresh: f32) -> (f64, f64) {
    let mut sum_sq = 0.0_f64;
    let mut sum_l1 = 0.0_f64;
    let mut count = 0_usize;
    for (i, &m) in mask.iter().enumerate() {
        if m >= thresh {
            let p = i * 4;
            for c in 0..3 {
                let d = f64::from(a[p + c]) - f64::from(b[p + c]);
                sum_sq += d * d;
                sum_l1 += d.abs();
                count += 1;
            }
        }
    }
    if count == 0 {
        return (f64::INFINITY, 0.0);
    }
    let mse = sum_sq / count as f64;
    let mean_l1 = sum_l1 / count as f64;
    let psnr = if mse <= 1.0e-12 {
        f64::INFINITY
    } else {
        10.0 * ((255.0 * 255.0) / mse).log10()
    };
    (psnr, mean_l1)
}

#[test]
fn solid_color_exact_fill() {
    let (w, h) = (48_u32, 48_u32);
    let color = [42_u8, 168, 210, 255];
    let mut img = Vec::with_capacity((w * h * 4) as usize);
    let mut mask = vec![0.0_f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let in_hole = (16..32).contains(&x) && (16..32).contains(&y);
            if in_hole {
                img.extend_from_slice(&[255, 0, 255, 255]);
                mask[(y * w + x) as usize] = 1.0;
            } else {
                img.extend_from_slice(&color);
            }
        }
    }
    let cfg = TeleaInpaintConfig {
        epsilon_radius: 5,
        mask_threshold: 0.5,
        mask_dilate_px: 0,
    };
    let res = inpaint_telea_rgba8(&img, w, h, &mask, &cfg).expect("inpaint solid");
    assert_eq!(res.metrics.masked_pixels, 256);
    assert_eq!(res.metrics.inpainted_pixels, 256);
    for (i, &m) in mask.iter().enumerate() {
        if m >= 0.5 {
            let p = i * 4;
            assert_eq!(&res.rgba[p..p + 4], &color);
        }
    }
}

#[test]
fn linear_gradient_ramp_reconstruction() {
    let (w, h) = (64_u32, 64_u32);
    let mut clean = vec![0_u8; (w * h * 4) as usize];
    let mut damaged = vec![0_u8; (w * h * 4) as usize];
    let mut mask = vec![0.0_f32; (w * h) as usize];

    for y in 0..h {
        for x in 0..w {
            let p = ((y * w + x) * 4) as usize;
            let r = (x * 3).min(255) as u8;
            let g = (y * 3).min(255) as u8;
            let b = ((x + y) * 2).min(255) as u8;
            clean[p..p + 4].copy_from_slice(&[r, g, b, 255]);
            if (20..44).contains(&x) && (20..44).contains(&y) {
                damaged[p..p + 4].copy_from_slice(&[0, 255, 0, 255]);
                mask[(y * w + x) as usize] = 1.0;
            } else {
                damaged[p..p + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }

    let cfg = TeleaInpaintConfig {
        epsilon_radius: 6,
        mask_threshold: 0.5,
        mask_dilate_px: 0,
    };
    let res = inpaint_telea_rgba8(&damaged, w, h, &mask, &cfg).expect("inpaint gradient");
    let (psnr, mean_l1) = compute_psnr_rgb(&clean, &res.rgba, &mask, 0.5);
    assert!(psnr >= 40.0, "expected PSNR >= 40 dB, got {psnr:.2}");
    assert!(mean_l1 <= 1.5, "expected mean_l1 <= 1.5 LSB, got {mean_l1:.3}");
}

#[test]
fn thin_wire_across_edges_continuity() {
    let (w, h) = (64_u32, 64_u32);
    let mut clean = vec![0_u8; (w * h * 4) as usize];
    let mut damaged = vec![0_u8; (w * h * 4) as usize];
    let mut mask = vec![0.0_f32; (w * h) as usize];

    for y in 0..h {
        for x in 0..w {
            let p = ((y * w + x) * 4) as usize;
            let px = if x < 32 {
                [30_u8, 40, 50, 255]
            } else {
                [210_u8, 195, 180, 255]
            };
            clean[p..p + 4].copy_from_slice(&px);
            // Horizontal 3 px wire crossing vertical step edge at x=32.
            if (30..33).contains(&y) {
                damaged[p..p + 4].copy_from_slice(&[255, 0, 0, 255]);
                mask[(y * w + x) as usize] = 1.0;
            } else {
                damaged[p..p + 4].copy_from_slice(&px);
            }
        }
    }

    let cfg = TeleaInpaintConfig {
        epsilon_radius: 5,
        mask_threshold: 0.5,
        mask_dilate_px: 0,
    };
    let res = inpaint_telea_rgba8(&damaged, w, h, &mask, &cfg).expect("inpaint wire");
    let (psnr, mean_l1) = compute_psnr_rgb(&clean, &res.rgba, &mask, 0.5);
    assert!(psnr >= 28.0, "expected wire PSNR >= 28 dB, got {psnr:.2}");
    assert!(mean_l1 <= 4.0, "expected boundary_continuity_L1 <= 4.0, got {mean_l1:.3}");
}

#[test]
fn unmasked_pixels_bitwise_unchanged() {
    let (w, h) = (32_u32, 32_u32);
    let mut img = vec![0_u8; (w * h * 4) as usize];
    let mut mask = vec![0.0_f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let p = ((y * w + x) * 4) as usize;
            img[p..p + 4].copy_from_slice(&[
                (x * 7) as u8,
                (y * 8) as u8,
                ((x ^ y) * 5) as u8,
                213,
            ]);
            if (12..18).contains(&x) && (12..18).contains(&y) {
                mask[(y * w + x) as usize] = 1.0;
            }
        }
    }

    let res = inpaint_telea_rgba8(&img, w, h, &mask, &TeleaInpaintConfig::default())
        .expect("inpaint bitwise check");
    for (i, &m) in mask.iter().enumerate() {
        let p = i * 4;
        if m < 0.5 {
            assert_eq!(&res.rgba[p..p + 4], &img[p..p + 4], "pixel {i} mutated");
        }
    }
}

#[test]
fn roto_mask_bridge_e2e() {
    let (w, h) = (64_u32, 64_u32);
    let bg = [80_u8, 120, 160, 255];
    let mut img = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let p = ((y * w + x) * 4) as usize;
            if (26..38).contains(&x) && (26..38).contains(&y) {
                img[p..p + 4].copy_from_slice(&[255, 20, 20, 255]);
            } else {
                img[p..p + 4].copy_from_slice(&bg);
            }
        }
    }

    let roto_cfg = RotoMaskConfig {
        width: w,
        height: h,
        time_sec: 0.0,
        flatness_tol_px: 0.5,
        max_subdivision_depth: 6,
        invert_output: false,
        subpaths: vec![RotoSubpath {
            id: "marker".to_owned(),
            vertices: vec![
                RotoVertex::corner(24.0, 24.0),
                RotoVertex::corner(40.0, 24.0),
                RotoVertex::corner(40.0, 40.0),
                RotoVertex::corner(24.0, 40.0),
            ],
            holes: vec![],
            keyframes: vec![],
            transform: RotoTransform::default(),
            fill_rule: Default::default(),
            combine_mode: Default::default(),
            inner_feather_px: 0.0,
            outer_feather_px: 0.0,
            feather_falloff: Default::default(),
            opacity: 1.0,
            inverted: false,
        }],
    };
    let mask = rasterize_roto_mask(&roto_cfg).expect("rasterize roto mask");
    let cfg = TeleaInpaintConfig {
        epsilon_radius: 5,
        mask_threshold: 0.5,
        mask_dilate_px: 1,
    };
    let res = inpaint_inside_roto_mask_rgba8(&img, &mask, &cfg).expect("roto bridge inpaint");
    for y in 26..38 {
        for x in 26..38 {
            let p = ((y * w + x) * 4) as usize;
            for c in 0..3 {
                assert!(
                    res.rgba[p + c].abs_diff(bg[c]) <= 3,
                    "roto marker residual too high at ({x},{y}) ch {c}"
                );
            }
        }
    }
}

#[test]
fn fail_closed_bounds_and_all_masked() {
    let rgba = vec![128_u8; 8 * 8 * 4];
    let all_masked = vec![1.0_f32; 8 * 8];
    let valid_mask = vec![0.0_f32; 8 * 8];
    let default_cfg = TeleaInpaintConfig::default();

    // 100% masked fails closed.
    assert!(matches!(
        inpaint_telea_rgba8(&rgba, 8, 8, &all_masked, &default_cfg),
        Err(VfxError::InvalidConfig { .. })
    ));

    // Invalid epsilon_radius.
    for eps in [0, MAX_EPSILON_RADIUS + 1] {
        let bad = TeleaInpaintConfig {
            epsilon_radius: eps,
            ..default_cfg
        };
        assert!(matches!(
            inpaint_telea_rgba8(&rgba, 8, 8, &valid_mask, &bad),
            Err(VfxError::InvalidConfig { .. })
        ));
    }

    // Invalid mask_dilate_px.
    let bad_dilate = TeleaInpaintConfig {
        mask_dilate_px: MAX_MASK_DILATE_PX + 1,
        ..default_cfg
    };
    assert!(matches!(
        inpaint_telea_rgba8(&rgba, 8, 8, &valid_mask, &bad_dilate),
        Err(VfxError::InvalidConfig { .. })
    ));

    // Mismatched buffer / oversized dim.
    assert!(matches!(
        inpaint_telea_rgba8(&rgba[..12], 8, 8, &valid_mask, &default_cfg),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        inpaint_telea_rgba8(&[], 8193, 1, &[], &default_cfg),
        Err(VfxError::InvalidConfig { .. })
    ));
}
