// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification for HDR-to-SDR WGSL tone-mapping shader validation,
//! ITU-R BT.2100 PQ/HLG EOTF reference points, BT.2020 -> BT.709 gamut mapping,
//! operator monotonicity, and fail-closed uniform/buffer validation.

use capstudio_shaders::{
    HDR_TONEMAP_WGSL, HdrToneMapUniforms, HdrTransferFunction, ShaderError, ToneMapOperator,
    bt2020_to_bt709, hlg_eotf, pq_eotf, tonemap_hdr_to_sdr_rgba8, validate_hdr_tonemap_wgsl,
};

/// Inverse SMPTE ST 2084 (PQ OETF) helper used to generate exact nit ramps in tests.
fn nits_to_pq(nits: f32) -> f32 {
    const M1: f32 = 0.159_301_76;
    const M2: f32 = 78.843_75;
    const C1: f32 = 0.835_937_5;
    const C2: f32 = 18.851_563;
    const C3: f32 = 18.687_5;
    let y = (nits / 10_000.0).clamp(0.0, 1.0);
    let ym1 = y.powf(M1);
    ((C1 + C2 * ym1) / (1.0 + C3 * ym1)).powf(M2)
}

#[test]
fn hdr_tonemap_wgsl_parses_and_validates_cleanly_in_naga() {
    validate_hdr_tonemap_wgsl().expect("HDR_TONEMAP_WGSL must validate cleanly in naga");
    assert!(HDR_TONEMAP_WGSL.contains("fn pq_eotf_scalar"));
    assert!(HDR_TONEMAP_WGSL.contains("fn hlg_eotf"));
    assert!(HDR_TONEMAP_WGSL.contains("fn bt2020_to_bt709"));
    assert!(HDR_TONEMAP_WGSL.contains("fn tonemap_agx"));
    assert!(HDR_TONEMAP_WGSL.contains("fn tonemap_reinhard_extended"));
    assert!(HDR_TONEMAP_WGSL.contains("fn tonemap_hable"));
    assert!(HDR_TONEMAP_WGSL.contains("fn linear_to_srgb_scalar"));
}

#[test]
fn pq_st2084_and_hlg_bt2100_eotf_match_itu_reference_points() {
    // SMPTE ST 2084 PQ reference points
    assert_eq!(pq_eotf(0.0), 0.0);
    assert!((pq_eotf(1.0) - 10_000.0).abs() < 1e-2);
    // ITU-R BT.2100 / BT.2408: PQ code ~0.5080784 corresponds to 100 nits
    assert!((pq_eotf(0.508_078_4) - 100.0).abs() < 0.15);
    // PQ code ~0.5806889 corresponds to 203 nits (SDR reference white)
    assert!((pq_eotf(0.580_688_9) - 203.0).abs() < 0.25);
    // PQ code ~0.7518271 corresponds to 1000 nits
    assert!((pq_eotf(0.751_827_1) - 1000.0).abs() < 1.0);
    // Out-of-bounds and non-finite PQ inputs stay bounded
    assert_eq!(pq_eotf(-0.25), 0.0);
    assert_eq!(pq_eotf(f32::NAN), 0.0);
    assert_eq!(pq_eotf(f32::INFINITY), 0.0);

    // ITU-R BT.2100 HLG EOTF reference points at 1000 nits peak (gamma = 1.2)
    assert_eq!(hlg_eotf([0.0, 0.0, 0.0], 1000.0), [0.0, 0.0, 0.0]);
    let white_1000 = hlg_eotf([1.0, 1.0, 1.0], 1000.0);
    for c in white_1000 {
        assert!((c - 1000.0).abs() < 1.0, "HLG white at 1000 nits got {c}");
    }
    // HLG 0.5 code -> inverse OETF = 1/12; at gamma=1.2, Y_d = 1000 * (1/12)^1.2 ~= 50.71 nits
    let mid_1000 = hlg_eotf([0.5, 0.5, 0.5], 1000.0);
    let expected_mid = 1000.0 * (1.0_f32 / 12.0).powf(1.2);
    for c in mid_1000 {
        assert!(
            (c - expected_mid).abs() < 0.2,
            "HLG 0.5 expected ~{expected_mid}, got {c}"
        );
    }
}

#[test]
fn all_operators_preserve_black_and_stay_monotonic_across_hdr_ramps() {
    let nit_ramp = [0.0_f32, 100.0, 203.0, 400.0, 800.0, 1000.0, 2000.0, 4000.0];
    let mut hdr_rgb = Vec::with_capacity(nit_ramp.len() * 3);
    for &nits in &nit_ramp {
        let pq = nits_to_pq(nits);
        hdr_rgb.extend_from_slice(&[pq, pq, pq]);
    }

    for operator in [
        ToneMapOperator::AgX,
        ToneMapOperator::ReinhardExtended,
        ToneMapOperator::HableFilmic,
    ] {
        let uniforms = HdrToneMapUniforms {
            transfer: HdrTransferFunction::PqSt2084,
            operator,
            peak_nits: 4000.0,
            target_sdr_nits: 203.0,
            exposure_ev: 0.0,
            saturation: 1.0,
            convert_bt2020_to_bt709: true,
        };
        let out = tonemap_hdr_to_sdr_rgba8(&hdr_rgb, nit_ramp.len() as u32, 1, &uniforms)
            .expect("tonemap PQ ramp");
        assert_eq!(out.len(), nit_ramp.len() * 4);

        // Pure black (0 nits) must remain 0 across RGB, alpha 255
        assert_eq!(&out[0..4], &[0, 0, 0, 255], "{operator:?} must preserve black");

        // Monotonic non-decreasing luminance across 0 -> 4000 nits with strictly positive lift
        let mut prev = 0_u8;
        for (i, &nits) in nit_ramp.iter().enumerate() {
            let r = out[i * 4];
            let g = out[i * 4 + 1];
            let b = out[i * 4 + 2];
            let a = out[i * 4 + 3];
            assert_eq!(a, 255);
            assert!(
                (i16::from(r) - i16::from(g)).abs() <= 1
                    && (i16::from(g) - i16::from(b)).abs() <= 1,
                "{operator:?} neutral ramp drifted at {nits} nits: [{r}, {g}, {b}]"
            );
            assert!(
                r >= prev,
                "{operator:?} violated monotonicity at {nits} nits: {r} < {prev}"
            );
            prev = r;
        }
        // Highlight roll-off: 4000 nits should reach bright SDR highlights (> 200)
        let peak_out = out[(nit_ramp.len() - 1) * 4];
        assert!(
            peak_out > 200,
            "{operator:?} peak highlight too dim: {peak_out}"
        );
    }
}

#[test]
fn bt2020_to_bt709_preserves_d65_white_and_bounds_wide_gamut_primaries() {
    let white = bt2020_to_bt709([1.0, 1.0, 1.0]);
    for c in white {
        assert!((c - 1.0).abs() < 1e-5, "D65 white drift: {c}");
    }

    // Pure BT.2020 primaries have negative lobes in BT.709; must clamp >= 0.0
    for primary in [[1.0_f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
        let mapped = bt2020_to_bt709(primary);
        for c in mapped {
            assert!(c.is_finite() && c >= 0.0);
        }
    }

    // Wide-gamut HDR primaries and extreme/non-finite samples must stay in [0, 255]
    let samples = [
        0.9_f32, 0.0, 0.0, // vivid BT.2020 red
        0.0, 0.9, 0.0, // vivid BT.2020 green
        0.0, 0.0, 0.9, // vivid BT.2020 blue
        f32::NAN, f32::INFINITY, f32::NEG_INFINITY, // non-finite resilience
    ];
    for transfer in [
        HdrTransferFunction::PqSt2084,
        HdrTransferFunction::HlgBt2100,
        HdrTransferFunction::LinearSdr,
    ] {
        let uniforms = HdrToneMapUniforms {
            transfer,
            operator: ToneMapOperator::AgX,
            convert_bt2020_to_bt709: true,
            ..HdrToneMapUniforms::default()
        };
        let out = tonemap_hdr_to_sdr_rgba8(&samples, 4, 1, &uniforms)
            .expect("wide-gamut tonemap must succeed");
        assert_eq!(out.len(), 16);
        // Non-finite pixel is sanitized to black with opaque alpha
        assert_eq!(&out[12..16], &[0, 0, 0, 255]);
    }
}

#[test]
fn uniforms_and_buffers_fail_closed_on_invalid_inputs() {
    HdrToneMapUniforms::default()
        .validate()
        .expect("default uniforms must validate");

    let invalid_uniforms = [
        HdrToneMapUniforms {
            peak_nits: 99.9,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            peak_nits: 10_000.1,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            peak_nits: f32::NAN,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            peak_nits: f32::INFINITY,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            target_sdr_nits: 79.0,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            target_sdr_nits: 401.0,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            target_sdr_nits: f32::NEG_INFINITY,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            exposure_ev: -6.1,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            exposure_ev: 6.1,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            exposure_ev: f32::NAN,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            saturation: -0.01,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            saturation: 2.01,
            ..HdrToneMapUniforms::default()
        },
        HdrToneMapUniforms {
            saturation: f32::INFINITY,
            ..HdrToneMapUniforms::default()
        },
    ];

    for bad in invalid_uniforms {
        assert!(
            matches!(bad.validate(), Err(ShaderError::InvalidUniform { .. })),
            "expected InvalidUniform for {bad:?}"
        );
        assert!(matches!(
            tonemap_hdr_to_sdr_rgba8(&[0.5, 0.5, 0.5], 1, 1, &bad),
            Err(ShaderError::InvalidUniform { .. })
        ));
    }

    let ok_u = HdrToneMapUniforms::default();
    // Zero dimensions rejected
    assert!(matches!(
        tonemap_hdr_to_sdr_rgba8(&[], 0, 1, &ok_u),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        tonemap_hdr_to_sdr_rgba8(&[], 1, 0, &ok_u),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    // Buffer length mismatch rejected
    assert!(matches!(
        tonemap_hdr_to_sdr_rgba8(&[0.5, 0.5], 1, 1, &ok_u),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        tonemap_hdr_to_sdr_rgba8(&[0.5; 9], 2, 2, &ok_u),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
