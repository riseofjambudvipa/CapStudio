// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for the 10-bit `Rgba16Float` -> `P010` BT.2020 HDR render pipeline (`M16.3b`).

use capstudio_render::{
    ColorWorkingSpace, HdrPipelineConfig, HdrPipelineToneMapper, HdrRenderPipeline,
    RenderSurfaceTier, aces2_jmh_tonemap_rgb, agx_tonemap_rgb, hlg_oetf, pq_oetf,
    rgba16f_to_p010_bt2020_cpu, validate_hdr_p010_wgsl,
};
use capstudio_shaders::{hlg_eotf, pq_eotf};

#[test]
fn rgba16f_to_p010_wgsl_validates_in_naga_with_zero_errors() {
    validate_hdr_p010_wgsl().expect("rgba16f_to_p010_bt2020.wgsl must validate cleanly in naga 31");
}

#[test]
fn pq_and_hlg_oetf_eotf_roundtrip_within_1e_4() {
    for &lin in &[0.0_f32, 0.001, 0.01, 0.1, 0.25, 0.5, 0.85, 1.0] {
        let pq_sig = pq_oetf(lin);
        let pq_back = pq_eotf(pq_sig) / 10_000.0;
        assert!(
            (pq_back - lin).abs() < 1e-4,
            "PQ roundtrip drift at {lin}: got {pq_back}"
        );

        let hlg_sig = hlg_oetf(lin);
        let hlg_nits = hlg_eotf([hlg_sig, hlg_sig, hlg_sig], 1000.0)[0];
        assert!(
            hlg_nits.is_finite() && (0.0..=1000.5).contains(&hlg_nits),
            "HLG EOTF out of bounds at {lin}: got {hlg_nits}"
        );
        if lin == 0.0 {
            assert!(hlg_nits.abs() < 1e-4);
        } else if (lin - 1.0).abs() < 1e-6 {
            assert!((hlg_nits - 1000.0).abs() < 1.0);
        }
    }
}

#[test]
fn agx_and_aces2_jmh_are_strictly_monotonic_from_zero_to_100_linear() {
    let samples = [0.0_f32, 0.05, 0.18, 0.5, 1.0, 2.5, 10.0, 40.0, 100.0];
    let mut prev_agx = -1.0_f32;
    let mut prev_punchy = -1.0_f32;
    let mut prev_aces = -1.0_f32;
    for &v in &samples {
        let a = agx_tonemap_rgb([v, v, v], false)[0];
        let p = agx_tonemap_rgb([v, v, v], true)[0];
        let m = aces2_jmh_tonemap_rgb([v, v, v], 1000.0)[0];
        assert!(a >= prev_agx && a <= 1.0, "AgX non-monotonic at {v}: {a} < {prev_agx}");
        assert!(p >= prev_punchy && p <= 1.0, "AgXPunchy non-monotonic at {v}: {p} < {prev_punchy}");
        assert!(m >= prev_aces && m <= 1.0, "ACES2 JMh non-monotonic at {v}: {m} < {prev_aces}");
        prev_agx = a;
        prev_punchy = p;
        prev_aces = m;
    }
    assert!(prev_aces > 0.8 && prev_agx > 0.8);
}

#[test]
fn p010_bit_packing_enforces_narrow_range_top_aligned_bits_and_neutral_gray() {
    let cfg = HdrPipelineConfig {
        width: 4,
        height: 4,
        working_space: ColorWorkingSpace::HdrRec2100Pq,
        tone_mapper: HdrPipelineToneMapper::Aces2Jmh,
        target_peak_nits: 1000.0,
        exposure_ev: 0.0,
        saturation: 1.0,
        tier: RenderSurfaceTier::DesktopStandard,
    };
    let gray = vec![[0.5_f32, 0.5, 0.5, 1.0]; 16];
    let frame = rgba16f_to_p010_bt2020_cpu(&gray, &cfg).expect("valid P010 conversion");
    assert_eq!(frame.y_plane.len(), 16);
    assert_eq!(frame.uv_plane.len(), 8);
    for &y16 in &frame.y_plane {
        assert_eq!(y16 & 0x3F, 0, "P010 low 6 bits must be zero");
        let y10 = y16 >> 6;
        assert!((64..=940).contains(&y10), "Y10 {y10} outside narrow range");
    }
    for &c16 in &frame.uv_plane {
        assert_eq!(c16 & 0x3F, 0, "P010 UV low 6 bits must be zero");
        let c10 = c16 >> 6;
        assert_eq!(c10, 512, "Neutral gray must map to exact 512 chroma");
    }
}

#[test]
fn hdr_pipeline_probe_enforces_vram_budget_and_rejects_invalid_inputs() {
    let ok_cfg = HdrPipelineConfig {
        width: 1920,
        height: 1080,
        working_space: ColorWorkingSpace::HdrRec2100Pq,
        tone_mapper: HdrPipelineToneMapper::Aces2Jmh,
        target_peak_nits: 1000.0,
        exposure_ev: 0.0,
        saturation: 1.0,
        tier: RenderSurfaceTier::DesktopStandard,
    };
    let report = HdrRenderPipeline::probe(&ok_cfg, None).expect("1080p desktop HDR probe passes");
    assert!(report.wgsl_validated);
    assert!(report.within_vram_budget);
    assert_eq!(report.rgba16f_vram_bytes, 1920 * 1080 * 8);
    assert_eq!(report.p010_bytes, 1920 * 1080 * 3);

    // Oversized 8K on MobileLowRam must fail VRAM/texture budget.
    let mut oom_cfg = ok_cfg.clone();
    oom_cfg.width = 7680;
    oom_cfg.height = 4320;
    oom_cfg.tier = RenderSurfaceTier::MobileLowRam;
    assert!(HdrRenderPipeline::probe(&oom_cfg, None).is_err());

    // Odd dimensions, out-of-range peak nits, and NaN pixels must fail closed.
    let mut odd_cfg = ok_cfg.clone();
    odd_cfg.width = 1921;
    assert!(HdrRenderPipeline::probe(&odd_cfg, None).is_err());

    let mut bad_nits = ok_cfg.clone();
    bad_nits.target_peak_nits = 50.0;
    assert!(HdrRenderPipeline::probe(&bad_nits, None).is_err());

    let small_cfg = HdrPipelineConfig { width: 2, height: 2, ..ok_cfg };
    let nan_buf = vec![[f32::NAN, 0.5, 0.5, 1.0]; 4];
    assert!(rgba16f_to_p010_bt2020_cpu(&nan_buf, &small_cfg).is_err());
}
