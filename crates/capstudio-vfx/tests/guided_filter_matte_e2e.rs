// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification for M24.2 Fast `O(N)` Guided Image Filter Matte Refiner.

use std::time::Instant;

use capstudio_vfx::{
    apply_refined_alpha_to_rgba8, refine_matte_luma_f32, refine_matte_rgba8, GuidedGuidanceMode,
    GuidedMatteConfig, MatteMorphology, VfxError, MAX_GUIDED_DIM, MAX_GUIDED_RADIUS,
    MAX_MORPH_RADIUS,
};

fn compute_psnr(gt: &[f32], pred: &[f32]) -> f64 {
    let mse: f64 = gt
        .iter()
        .zip(pred.iter())
        .map(|(&a, &b)| {
            let d = f64::from(a - b);
            d * d
        })
        .sum::<f64>()
        / (gt.len() as f64);
    if mse <= 1e-12 {
        120.0
    } else {
        -10.0 * mse.log10()
    }
}

fn compute_iou(gt: &[f32], pred: &[f32]) -> f64 {
    let mut inter = 0_usize;
    let mut union = 0_usize;
    for (&g, &p) in gt.iter().zip(pred.iter()) {
        let gf = g >= 0.5;
        let pf = p >= 0.5;
        if gf && pf {
            inter += 1;
        }
        if gf || pf {
            union += 1;
        }
    }
    if union == 0 {
        1.0
    } else {
        inter as f64 / union as f64
    }
}

#[test]
fn guided_filter_aligns_coarse_matte_to_sharp_guidance_edges_and_improves_psnr() {
    let w = 64_u32;
    let h = 64_u32;
    let mut guidance_rgba = vec![0_u8; (w * h * 4) as usize];
    let mut gt_alpha = vec![0.0_f32; (w * h) as usize];
    let mut coarse_alpha = vec![0.0_f32; (w * h) as usize];

    // Ground truth: bright foreground circle (radius 18) on dark background.
    // Coarse matte: blocky/blurred and shifted boundary + deterministic speckle noise.
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            let dx = x as f32 - 32.0;
            let dy = y as f32 - 32.0;
            let dist = (dx * dx + dy * dy).sqrt();
            let inside = dist <= 18.0;

            gt_alpha[idx] = if inside { 1.0 } else { 0.0 };
            let px = idx * 4;
            if inside {
                guidance_rgba[px] = 235;
                guidance_rgba[px + 1] = 220;
                guidance_rgba[px + 2] = 205;
                guidance_rgba[px + 3] = 255;
            } else {
                guidance_rgba[px] = 22;
                guidance_rgba[px + 1] = 28;
                guidance_rgba[px + 2] = 36;
                guidance_rgba[px + 3] = 255;
            }

            // Realistic 8x blocky neural-segmentation coarse matte around the circle.
            let bx = ((x / 8) * 8 + 4) as f32 - 32.0;
            let by = ((y / 8) * 8 + 4) as f32 - 32.0;
            coarse_alpha[idx] = if (bx * bx + by * by).sqrt() <= 18.0 {
                1.0
            } else {
                0.0
            };
        }
    }

    let coarse_psnr = compute_psnr(&gt_alpha, &coarse_alpha);
    let coarse_iou = compute_iou(&gt_alpha, &coarse_alpha);

    for mode in [GuidedGuidanceMode::Luma, GuidedGuidanceMode::Rgb] {
        let cfg = GuidedMatteConfig {
            radius: 8,
            eps: 1e-4,
            guidance_mode: mode,
            morphology: MatteMorphology::None,
            morph_radius: 0,
        };
        let res = refine_matte_rgba8(&guidance_rgba, &coarse_alpha, w, h, &cfg)
            .expect("guided refine succeeds");
        assert_eq!(res.refined_alpha.len(), (w * h) as usize);
        assert!(res
            .refined_alpha
            .iter()
            .all(|&a| a.is_finite() && (0.0..=1.0).contains(&a)));

        let refined_psnr = compute_psnr(&gt_alpha, &res.refined_alpha);
        let refined_iou = compute_iou(&gt_alpha, &res.refined_alpha);
        assert!(
            refined_psnr > coarse_psnr + 4.0,
            "mode={mode:?} expected >= +4 dB PSNR gain: coarse={coarse_psnr:.2}, refined={refined_psnr:.2}"
        );
        assert!(
            refined_iou > coarse_iou && refined_iou >= 0.96,
            "mode={mode:?} expected edge-aligned IoU >= 0.96: coarse={coarse_iou:.4}, refined={refined_iou:.4}"
        );
        assert!(res.metrics.min_alpha >= 0.0 && res.metrics.max_alpha <= 1.0);
    }

    // Also test writing refined alpha back into RGBA8 in place.
    let cfg = GuidedMatteConfig::default();
    let res = refine_matte_rgba8(&guidance_rgba, &coarse_alpha, w, h, &cfg).expect("rgb refine");
    let mut out_rgba = guidance_rgba.clone();
    apply_refined_alpha_to_rgba8(&mut out_rgba, &res.refined_alpha).expect("apply alpha");
    assert_eq!(out_rgba[3], (res.refined_alpha[0] * 255.0).round() as u8);
}

#[test]
fn rgb_guidance_refines_isoluminant_color_boundary_where_luma_is_flat() {
    let w = 48_u32;
    let h = 48_u32;
    let mut rgba = vec![0_u8; (w * h * 4) as usize];
    let mut gt = vec![0.0_f32; (w * h) as usize];
    let mut coarse = vec![0.0_f32; (w * h) as usize];

    // Left half (x < 24): magenta (255, 0, 255) -> Rec.709 luma ~ 0.2848.
    // Right half (x >= 24): dark green (0, 102, 0) -> Rec.709 luma ~ 0.2861 (nearly isoluminant!).
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            let px = idx * 4;
            if x < 24 {
                rgba[px] = 255;
                rgba[px + 1] = 0;
                rgba[px + 2] = 255;
                rgba[px + 3] = 255;
                gt[idx] = 1.0;
            } else {
                rgba[px] = 0;
                rgba[px + 1] = 102;
                rgba[px + 2] = 0;
                rgba[px + 3] = 255;
                gt[idx] = 0.0;
            }
            // Wide blurred ramp across x in [18..30].
            coarse[idx] = ((30.0 - x as f32) / 12.0).clamp(0.0, 1.0);
        }
    }

    let rgb_res = refine_matte_rgba8(
        &rgba,
        &coarse,
        w,
        h,
        &GuidedMatteConfig {
            radius: 6,
            eps: 1e-4,
            guidance_mode: GuidedGuidanceMode::Rgb,
            morphology: MatteMorphology::None,
            morph_radius: 0,
        },
    )
    .expect("rgb guided refine");

    let luma_res = refine_matte_rgba8(
        &rgba,
        &coarse,
        w,
        h,
        &GuidedMatteConfig {
            radius: 6,
            eps: 1e-4,
            guidance_mode: GuidedGuidanceMode::Luma,
            morphology: MatteMorphology::None,
            morph_radius: 0,
        },
    )
    .expect("luma guided refine");

    let rgb_psnr = compute_psnr(&gt, &rgb_res.refined_alpha);
    let luma_psnr = compute_psnr(&gt, &luma_res.refined_alpha);
    assert!(
        rgb_psnr > luma_psnr + 4.0,
        "RGB covariance mode must beat scalar luma on isoluminant edges: rgb={rgb_psnr:.2}, luma={luma_psnr:.2}"
    );
}

#[test]
fn flat_region_smooths_noise_when_variance_much_less_than_eps() {
    let w = 32_u32;
    let h = 32_u32;
    let n = (w * h) as usize;
    let flat_guide = vec![0.5_f32; n];
    let noisy_alpha: Vec<f32> = (0..n)
        .map(|i| if (i + i / w as usize).is_multiple_of(2) { 0.8 } else { 0.2 })
        .collect();

    let res = refine_matte_luma_f32(
        &flat_guide,
        &noisy_alpha,
        w,
        h,
        &GuidedMatteConfig {
            radius: 4,
            eps: 1e-2,
            guidance_mode: GuidedGuidanceMode::Luma,
            morphology: MatteMorphology::None,
            morph_radius: 0,
        },
    )
    .expect("flat guide refine");

    let variance = |v: &[f32]| -> f64 {
        let mean = v.iter().map(|&x| f64::from(x)).sum::<f64>() / v.len() as f64;
        v.iter()
            .map(|&x| {
                let d = f64::from(x) - mean;
                d * d
            })
            .sum::<f64>()
            / v.len() as f64
    };
    let var_before = variance(&noisy_alpha);
    let var_after = variance(&res.refined_alpha);
    assert!(
        var_after < var_before * 0.05,
        "expected >95% variance drop on flat guidance: before={var_before:.5}, after={var_after:.5}"
    );
    assert!((res.metrics.mean_alpha_after - 0.5).abs() < 0.02);
}

#[test]
fn separable_morphology_prepass_erodes_dilates_opens_and_closes() {
    let w = 24_u32;
    let h = 24_u32;
    let n = (w * h) as usize;
    let guide = vec![0.5_f32; n];
    let mut alpha = vec![0.0_f32; n];

    // 10x10 solid foreground square at [7..17, 7..17].
    for y in 7..17 {
        for x in 7..17 {
            alpha[(y * w + x) as usize] = 1.0;
        }
    }
    // Add an isolated 1px background speckle at (2, 2) and a 1px interior pinhole at (12, 12).
    alpha[(2 * w + 2) as usize] = 1.0;
    alpha[(12 * w + 12) as usize] = 0.0;

    let run = |morphology: MatteMorphology| {
        refine_matte_luma_f32(
            &guide,
            &alpha,
            w,
            h,
            &GuidedMatteConfig {
                radius: 1,
                eps: 1e-3,
                guidance_mode: GuidedGuidanceMode::Luma,
                morphology,
                morph_radius: 1,
            },
        )
        .expect("morph refine")
    };

    let base = run(MatteMorphology::None);
    let eroded = run(MatteMorphology::Erode);
    let dilated = run(MatteMorphology::Dilate);
    let opened = run(MatteMorphology::Open);
    let closed = run(MatteMorphology::Close);

    assert!(eroded.metrics.mean_alpha_after < base.metrics.mean_alpha_after);
    assert!(dilated.metrics.mean_alpha_after > base.metrics.mean_alpha_after);
    // Open eliminates the isolated 1px speckle at (2, 2).
    assert!(opened.refined_alpha[(2 * w + 2) as usize] < 0.05);
    // Close fills the 1px interior pinhole at (12, 12).
    assert!(closed.refined_alpha[(12 * w + 12) as usize] > 0.95);
}

#[test]
fn integral_image_runtime_is_invariant_to_filter_radius() {
    let w = 128_u32;
    let h = 128_u32;
    let n = (w * h) as usize;
    let guide: Vec<f32> = (0..n).map(|i| ((i * 37) % 256) as f32 / 255.0).collect();
    let alpha: Vec<f32> = (0..n).map(|i| if i % 2 == 0 { 0.9 } else { 0.1 }).collect();

    let cfg_small = GuidedMatteConfig {
        radius: 2,
        eps: 1e-3,
        guidance_mode: GuidedGuidanceMode::Luma,
        morphology: MatteMorphology::None,
        morph_radius: 0,
    };
    let cfg_large = GuidedMatteConfig {
        radius: 24,
        ..cfg_small
    };

    // Warmup.
    let _ = refine_matte_luma_f32(&guide, &alpha, w, h, &cfg_small).expect("warmup");

    let t0 = Instant::now();
    for _ in 0..5 {
        let _ = refine_matte_luma_f32(&guide, &alpha, w, h, &cfg_small).expect("small radius");
    }
    let dt_small = t0.elapsed().as_secs_f64().max(1e-6);

    let t1 = Instant::now();
    for _ in 0..5 {
        let _ = refine_matte_luma_f32(&guide, &alpha, w, h, &cfg_large).expect("large radius");
    }
    let dt_large = t1.elapsed().as_secs_f64().max(1e-6);

    // Naive O(N*r^2) would be ~96x slower for r=24 vs r=2; O(N) integral image stays ~1x.
    assert!(
        dt_large < dt_small * 4.0,
        "expected O(N) radius invariance: r=2 took {dt_small:.4}s, r=24 took {dt_large:.4}s"
    );
}

#[test]
fn fails_closed_on_invalid_config_dimensions_and_non_finite_inputs() {
    let guide = vec![0.5_f32; 16];
    let alpha = vec![0.5_f32; 16];
    let rgba = vec![128_u8; 64];
    let cfg = GuidedMatteConfig::default();

    // Invalid radius / eps / morph_radius.
    assert!(matches!(
        refine_matte_luma_f32(
            &guide,
            &alpha,
            4,
            4,
            &GuidedMatteConfig { radius: 0, ..cfg }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        refine_matte_luma_f32(
            &guide,
            &alpha,
            4,
            4,
            &GuidedMatteConfig {
                radius: MAX_GUIDED_RADIUS + 1,
                ..cfg
            }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        refine_matte_luma_f32(
            &guide,
            &alpha,
            4,
            4,
            &GuidedMatteConfig { eps: 0.0, ..cfg }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        refine_matte_luma_f32(
            &guide,
            &alpha,
            4,
            4,
            &GuidedMatteConfig {
                eps: f64::NAN,
                ..cfg
            }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        refine_matte_luma_f32(
            &guide,
            &alpha,
            4,
            4,
            &GuidedMatteConfig {
                morph_radius: MAX_MORPH_RADIUS + 1,
                ..cfg
            }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));

    // Zero or oversized dimensions.
    assert!(matches!(
        refine_matte_luma_f32(&[], &[], 0, 4, &cfg),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        refine_matte_luma_f32(&guide, &alpha, MAX_GUIDED_DIM + 1, 1, &cfg),
        Err(VfxError::InvalidConfig { .. })
    ));

    // Buffer length mismatch.
    assert!(matches!(
        refine_matte_rgba8(&rgba[..60], &alpha, 4, 4, &cfg),
        Err(VfxError::InvalidConfig { .. })
    ));

    // Non-finite inputs rejected fail-closed.
    let mut bad_alpha = alpha.clone();
    bad_alpha[3] = f32::NAN;
    assert!(matches!(
        refine_matte_luma_f32(&guide, &bad_alpha, 4, 4, &cfg),
        Err(VfxError::InvalidConfig { .. })
    ));

    let mut bad_guide = guide.clone();
    bad_guide[2] = f32::INFINITY;
    assert!(matches!(
        refine_matte_luma_f32(&bad_guide, &alpha, 4, 4, &cfg),
        Err(VfxError::InvalidConfig { .. })
    ));

    let mut target_rgba = rgba.clone();
    assert!(matches!(
        apply_refined_alpha_to_rgba8(&mut target_rgba, &bad_alpha),
        Err(VfxError::InvalidConfig { .. })
    ));
}
