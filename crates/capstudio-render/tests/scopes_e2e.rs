// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification for broadcast video scopes (`RGBA8` SDR and `RGBA32F` HDR).

use capstudio_render::{
    MAX_HISTOGRAM_BINS, MAX_SCOPE_COLUMNS, MAX_SCOPE_DIMENSION, MAX_VECTORSCOPE_SIZE,
    MIN_HISTOGRAM_BINS, MIN_SCOPE_COLUMNS, MIN_VECTORSCOPE_SIZE, RenderError, ScopeColorSpace,
    ScopeConfig, VideoScopesReport, compute_scopes_rgba8, compute_scopes_rgba32f,
};

fn solid_rgba8(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        buf.extend_from_slice(&rgba);
    }
    buf
}

fn find_dominant_vectorscope_cell(density_grid: &[u32], size: usize) -> (usize, usize) {
    let (idx, &count) = density_grid
        .iter()
        .enumerate()
        .max_by_key(|&(_, c)| c)
        .expect("non-empty density grid");
    assert!(count > 0, "expected non-zero dominant cell");
    (idx % size, idx / size)
}

#[test]
fn pure_black_and_pure_white_rgba8_exact_ire_histograms_and_serde() {
    let cfg = ScopeConfig::default();

    let black_buf = solid_rgba8(32, 16, [0, 0, 0, 255]);
    let black = compute_scopes_rgba8(32, 16, &black_buf, &cfg).expect("pure black scopes");
    assert!(black.gamut_stats.broadcast_safe);
    assert_eq!(black.gamut_stats.below_legal_pct, 0.0);
    assert_eq!(black.gamut_stats.above_legal_pct, 0.0);
    assert!((black.gamut_stats.peak_luma_ire - 0.0).abs() < 1e-4);
    assert!((black.gamut_stats.avg_luma_ire - 0.0).abs() < 1e-4);
    assert_eq!(black.luma_waveform.len(), cfg.columns);
    assert!(black.luma_waveform.iter().all(|c| c.min_ire == 0.0 && c.max_ire == 0.0 && c.avg_ire == 0.0));
    assert!(black.rgb_parade.r.iter().all(|c| c.avg == 0.0 && c.peak == 0.0));
    assert_eq!(black.histogram.luma_counts[0], 32 * 16);
    assert!((black.histogram.luma_norm[0] - 1.0).abs() < 1e-6);
    assert_eq!(black.histogram.luma_counts[255], 0);
    assert_eq!(black.vectorscope.peak_saturation, 0.0);
    assert_eq!(black.vectorscope.skin_tone_alignment_pct, 0.0);

    let white_buf = solid_rgba8(32, 16, [255, 255, 255, 255]);
    let white = compute_scopes_rgba8(32, 16, &white_buf, &cfg).expect("pure white scopes");
    assert!(white.gamut_stats.broadcast_safe);
    assert!((white.gamut_stats.peak_luma_ire - 100.0).abs() < 1e-3);
    assert!((white.gamut_stats.avg_luma_ire - 100.0).abs() < 1e-3);
    assert!(white.luma_waveform.iter().all(|c| (c.min_ire - 100.0).abs() < 1e-3 && (c.max_ire - 100.0).abs() < 1e-3));
    assert!(white.rgb_parade.g.iter().all(|c| (c.avg - 1.0).abs() < 1e-5 && (c.peak - 1.0).abs() < 1e-5));
    assert_eq!(white.histogram.r_counts[255], 32 * 16);
    assert_eq!(white.histogram.g_counts[255], 32 * 16);
    assert_eq!(white.histogram.b_counts[255], 32 * 16);
    assert_eq!(white.histogram.luma_counts[255], 32 * 16);
    assert!(white.vectorscope.peak_saturation < 1e-5);

    // Compile-time verification that VideoScopesReport implements Serialize + Deserialize + Clone + Debug.
    fn assert_report_traits<T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + std::fmt::Debug>() {}
    assert_report_traits::<VideoScopesReport>();
    assert_eq!(white.clone(), white);
}

#[test]
fn smpte_bars_and_saturated_primaries_verify_parade_histogram_and_vectorscope_quadrants() {
    // 64x16 frame with 4 equal vertical stripes: Red, Green, Blue, White.
    let width = 64_u32;
    let height = 16_u32;
    let mut bars = Vec::with_capacity((width * height * 4) as usize);
    for _y in 0..height {
        for x in 0..width {
            let px = match x / 16 {
                0 => [255, 0, 0, 255],
                1 => [0, 255, 0, 255],
                2 => [0, 0, 255, 255],
                _ => [255, 255, 255, 255],
            };
            bars.extend_from_slice(&px);
        }
    }

    let cfg = ScopeConfig {
        columns: 16,
        bins: 256,
        vectorscope_size: 64,
        color_space: ScopeColorSpace::Rec709,
        legal_range_min: 0.0,
        legal_range_max: 1.0,
    };
    let report = compute_scopes_rgba8(width, height, &bars, &cfg).expect("color bars scopes");
    assert!(report.gamut_stats.broadcast_safe);

    // Stripe 0 (cols 0..4): Red -> ~21.26 IRE, R=1, G=0, B=0.
    for col in 0..4 {
        assert!((report.luma_waveform[col].avg_ire - 21.26).abs() < 0.05);
        assert!((report.rgb_parade.r[col].peak - 1.0).abs() < 1e-5);
        assert_eq!(report.rgb_parade.g[col].peak, 0.0);
        assert_eq!(report.rgb_parade.b[col].peak, 0.0);
    }
    // Stripe 1 (cols 4..8): Green -> ~71.52 IRE, G=1, R=0, B=0.
    for col in 4..8 {
        assert!((report.luma_waveform[col].avg_ire - 71.52).abs() < 0.05);
        assert!((report.rgb_parade.g[col].peak - 1.0).abs() < 1e-5);
        assert_eq!(report.rgb_parade.r[col].peak, 0.0);
    }
    // Stripe 2 (cols 8..12): Blue -> ~7.22 IRE, B=1, R=0, G=0.
    for col in 8..12 {
        assert!((report.luma_waveform[col].avg_ire - 7.22).abs() < 0.05);
        assert!((report.rgb_parade.b[col].peak - 1.0).abs() < 1e-5);
        assert_eq!(report.rgb_parade.r[col].peak, 0.0);
    }
    // Stripe 3 (cols 12..16): White -> 100.0 IRE, R=G=B=1.
    for col in 12..16 {
        assert!((report.luma_waveform[col].avg_ire - 100.0).abs() < 0.05);
        assert!((report.rgb_parade.r[col].peak - 1.0).abs() < 1e-5);
        assert!((report.rgb_parade.g[col].peak - 1.0).abs() < 1e-5);
        assert!((report.rgb_parade.b[col].peak - 1.0).abs() < 1e-5);
    }

    // Histogram spikes: each primary channel is 0 in 2 stripes (50%) and 255 in 2 stripes (50%).
    let half = (width * height) / 2;
    assert_eq!(report.histogram.r_counts[0], half);
    assert_eq!(report.histogram.r_counts[255], half);
    assert_eq!(report.histogram.g_counts[0], half);
    assert_eq!(report.histogram.g_counts[255], half);
    assert_eq!(report.histogram.b_counts[0], half);
    assert_eq!(report.histogram.b_counts[255], half);

    // Vectorscope quadrant checks for pure R, G, B (size=64, center ~31.5).
    let mid = cfg.vectorscope_size / 2;
    let red_rep = compute_scopes_rgba8(16, 16, &solid_rgba8(16, 16, [255, 0, 0, 255]), &cfg).unwrap();
    let (rx, ry) = find_dominant_vectorscope_cell(&red_rep.vectorscope.density_grid, cfg.vectorscope_size);
    assert!(rx < mid && ry < mid, "Red must lie in upper-left (Cb<0, Cr>0): ({rx}, {ry})");
    assert!(red_rep.vectorscope.peak_saturation > 1.0);

    let green_rep = compute_scopes_rgba8(16, 16, &solid_rgba8(16, 16, [0, 255, 0, 255]), &cfg).unwrap();
    let (gx, gy) = find_dominant_vectorscope_cell(&green_rep.vectorscope.density_grid, cfg.vectorscope_size);
    assert!(gx < mid && gy >= mid, "Green must lie in lower-left (Cb<0, Cr<0): ({gx}, {gy})");

    let blue_rep = compute_scopes_rgba8(16, 16, &solid_rgba8(16, 16, [0, 0, 255, 255]), &cfg).unwrap();
    let (bx, by) = find_dominant_vectorscope_cell(&blue_rep.vectorscope.density_grid, cfg.vectorscope_size);
    assert!(bx >= mid && by >= mid, "Blue must lie in lower-right (Cb>0, Cr<0): ({bx}, {by})");
}

#[test]
fn skin_tone_i_line_alignment_and_bt2020_luma_differentiation() {
    let cfg_709 = ScopeConfig::default();
    let skin_buf = solid_rgba8(16, 16, [199, 140, 107, 255]);
    let skin_rep = compute_scopes_rgba8(16, 16, &skin_buf, &cfg_709).expect("skin tone scopes");
    assert!(
        skin_rep.vectorscope.skin_tone_alignment_pct > 99.0,
        "warm skin tone must align with 123-deg I-line, got {}",
        skin_rep.vectorscope.skin_tone_alignment_pct
    );

    let green_buf = solid_rgba8(16, 16, [0, 255, 0, 255]);
    let green_709 = compute_scopes_rgba8(16, 16, &green_buf, &cfg_709).expect("green 709");
    let cfg_2020 = ScopeConfig {
        color_space: ScopeColorSpace::Bt2020,
        ..cfg_709
    };
    let green_2020 = compute_scopes_rgba8(16, 16, &green_buf, &cfg_2020).expect("green 2020");
    assert_eq!(green_709.vectorscope.skin_tone_alignment_pct, 0.0);
    assert!((green_709.gamut_stats.avg_luma_ire - 71.52).abs() < 0.05);
    assert!((green_2020.gamut_stats.avg_luma_ire - 67.80).abs() < 0.05);
}

#[test]
fn hdr_rgba32f_super_white_and_sub_black_gamut_violation_detection() {
    let cfg = ScopeConfig {
        color_space: ScopeColorSpace::Bt2020,
        ..ScopeConfig::default()
    };

    // 16x16 HDR frame: half legal mid-gray (0.5), half super-white (1.5).
    let mut hdr_buf = Vec::with_capacity(16 * 16 * 4);
    for i in 0..(16 * 16) {
        if i % 2 == 0 {
            hdr_buf.extend_from_slice(&[0.5_f32, 0.5, 0.5, 1.0]);
        } else {
            hdr_buf.extend_from_slice(&[1.5_f32, 1.5, 1.5, 1.0]);
        }
    }
    let report = compute_scopes_rgba32f(16, 16, &hdr_buf, &cfg).expect("hdr scopes");
    assert!(!report.gamut_stats.broadcast_safe);
    assert!((report.gamut_stats.above_legal_pct - 50.0).abs() < 1e-3);
    assert_eq!(report.gamut_stats.below_legal_pct, 0.0);
    assert!((report.gamut_stats.peak_luma_ire - 150.0).abs() < 1e-2);
    assert!((report.gamut_stats.avg_luma_ire - 100.0).abs() < 1e-2);

    // Sub-black HDR pixel (-0.1) triggers below_legal_pct > 0 and broadcast_safe == false.
    let sub_black = vec![-0.1_f32, 0.0, 0.0, 1.0, 0.5, 0.5, 0.5, 1.0, 0.5, 0.5, 0.5, 1.0, 0.5, 0.5, 0.5, 1.0];
    let sub_rep = compute_scopes_rgba32f(2, 2, &sub_black, &cfg).expect("sub-black scopes");
    assert!(!sub_rep.gamut_stats.broadcast_safe);
    assert!((sub_rep.gamut_stats.below_legal_pct - 25.0).abs() < 1e-3);
    assert_eq!(sub_rep.gamut_stats.above_legal_pct, 0.0);

    // Studio legal range (16..235 / 255) flags pure 0 as below-legal.
    let studio_cfg = ScopeConfig {
        legal_range_min: 16.0 / 255.0,
        legal_range_max: 235.0 / 255.0,
        ..ScopeConfig::default()
    };
    let studio_black = compute_scopes_rgba8(8, 8, &solid_rgba8(8, 8, [0, 0, 0, 255]), &studio_cfg)
        .expect("studio black");
    assert!(!studio_black.gamut_stats.broadcast_safe);
    assert!((studio_black.gamut_stats.below_legal_pct - 100.0).abs() < 1e-3);
}

#[test]
fn negative_rejects_zero_dims_oversized_truncated_nan_inf_and_invalid_config() {
    let cfg = ScopeConfig::default();

    // Zero width, zero height, and oversized (> 8K) dimensions.
    assert!(matches!(
        compute_scopes_rgba8(0, 16, &[], &cfg),
        Err(RenderError::InvalidDimensions { .. })
    ));
    assert!(matches!(
        compute_scopes_rgba8(16, 0, &[], &cfg),
        Err(RenderError::InvalidDimensions { .. })
    ));
    assert!(matches!(
        compute_scopes_rgba32f(MAX_SCOPE_DIMENSION + 1, 2, &[], &cfg),
        Err(RenderError::InvalidDimensions { .. })
    ));

    // Truncated buffers.
    assert!(matches!(
        compute_scopes_rgba8(4, 4, &[0_u8; 12], &cfg),
        Err(RenderError::InvalidArgument(_))
    ));
    assert!(matches!(
        compute_scopes_rgba32f(4, 4, &[0.0_f32; 12], &cfg),
        Err(RenderError::InvalidArgument(_))
    ));

    // NaN / +Inf / -Inf rejection in rgba32f.
    for bad_val in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut buf = vec![0.5_f32; 4 * 4 * 4];
        buf[5] = bad_val;
        assert!(matches!(
            compute_scopes_rgba32f(4, 4, &buf, &cfg),
            Err(RenderError::InvalidArgument(_))
        ));
    }

    // Invalid config bounds fail-closed.
    let valid_buf = solid_rgba8(4, 4, [128, 128, 128, 255]);
    let bad_configs = [
        ScopeConfig { columns: 0, ..cfg },
        ScopeConfig { columns: MAX_SCOPE_COLUMNS + 1, ..cfg },
        ScopeConfig { bins: MIN_HISTOGRAM_BINS - 1, ..cfg },
        ScopeConfig { bins: MAX_HISTOGRAM_BINS + 1, ..cfg },
        ScopeConfig { vectorscope_size: MIN_VECTORSCOPE_SIZE - 1, ..cfg },
        ScopeConfig { vectorscope_size: MAX_VECTORSCOPE_SIZE + 1, ..cfg },
        ScopeConfig { legal_range_min: 1.0, legal_range_max: 1.0, ..cfg },
        ScopeConfig { legal_range_min: 1.1, legal_range_max: 0.9, ..cfg },
        ScopeConfig { legal_range_min: f32::NAN, ..cfg },
    ];
    for bad_cfg in bad_configs {
        assert!(matches!(
            compute_scopes_rgba8(4, 4, &valid_buf, &bad_cfg),
            Err(RenderError::InvalidArgument(_))
        ));
    }

    // Clamping helper brings out-of-range resolution fields into valid bounds.
    let clamped = ScopeConfig {
        columns: 2,
        bins: 999,
        vectorscope_size: 4,
        ..cfg
    }
    .clamped();
    assert_eq!(clamped.columns, MIN_SCOPE_COLUMNS);
    assert_eq!(clamped.bins, MAX_HISTOGRAM_BINS);
    assert_eq!(clamped.vectorscope_size, MIN_VECTORSCOPE_SIZE);
    assert!(compute_scopes_rgba8(4, 4, &valid_buf, &clamped).is_ok());
}
