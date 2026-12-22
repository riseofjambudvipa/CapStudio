// SPDX-License-Identifier: Apache-2.0

//! End-to-end deterministic golden regression gates for Milestone 23 (M23.1–M23.5):
//! - M23.1 Multi-Cam GCC-PHAT sync (subsample delay accuracy < 0.25, PSR >= 6.0)
//! - M23.2 `.cube` tetrahedral LUT (err <= 1e-5), WGSL valid, CIE gamut violations
//! - M23.3 Gyro quaternion stabilization (jitter reduction & zoom <= max_zoom)
//! - M23.4 Dynamic EQ, split-band de-esser & STFT dialogue isolate (SNR & no denormals)
//! - M23.5 Broadcast caption compliance (Netflix 24fps, Devanagari virama, Arabic BiDi)

use std::f64::consts::TAU;

use capstudio_audio::dynamic_eq_isolate::{
    DENORMAL_FLUSH_THRESHOLD, DialogueIsolateConfig, DynamicEqBandConfig, DynamicEqIsolateRequest,
    MIN_SPECTRAL_FLOOR_BETA, SplitDeEsserConfig, process_dynamic_eq_isolate,
};
use capstudio_audio::multicam_sync::{
    DEFAULT_MIN_PSR, MulticamSyncConfig, MulticamSyncRequest, MulticamSyncStatus,
    sync_multicam_audio,
};
use capstudio_interchange::caption_compliance::{
    BIDI_FSI, BIDI_PDI, CaptionComplianceRequest, CaptionCue, CaptionStandard,
    isolate_arabic_bidi, segment_grapheme_clusters, validate_and_fix_captions,
    wrap_lines_grapheme_safe,
};
use capstudio_shaders::lut_cube_cie::{
    CIE_HIST_DIM, CubeLutDocument, CubeLutKind, LutCubeCieRequest, run_lut_cube_cie,
    validate_lut_tetrahedral_cie_wgsl,
};
use capstudio_vfx::gyro_stabilize::{
    GyroSample, GyroSmootherKind, GyroStabilizeConfig, UnitQuat, run_gyro_stabilize,
};

const SR: u32 = 48_000;

fn rms_f32(xs: &[f32]) -> f64 {
    if xs.is_empty() { return 0.0; }
    (xs.iter().map(|&v| (v as f64) * (v as f64)).sum::<f64>() / xs.len() as f64).sqrt()
}

fn identity_cube_3d(size: usize) -> CubeLutDocument {
    let mut data = Vec::with_capacity(size * size * size);
    let denom = (size - 1) as f32;
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                data.push([r as f32 / denom, g as f32 / denom, b as f32 / denom]);
            }
        }
    }
    CubeLutDocument {
        title: Some("M23 Golden Identity".to_string()),
        kind: CubeLutKind::Lut3D,
        size,
        domain_min: [0.0, 0.0, 0.0],
        domain_max: [1.0, 1.0, 1.0],
        data,
    }
}

fn ang_vel_variance(quats: &[UnitQuat]) -> f64 {
    if quats.len() < 3 { return 0.0; }
    let diffs: Vec<f64> = quats
        .windows(2)
        .map(|w| 2.0 * w[1].hamilton_mul(w[0].conjugate()).normalize().w.abs().clamp(0.0, 1.0).acos())
        .collect();
    let mean = diffs.iter().sum::<f64>() / diffs.len() as f64;
    diffs.iter().map(|&v| (v - mean) * (v - mean)).sum::<f64>() / diffs.len() as f64
}

#[test]
fn m23_1_multicam_sync_subsample_accuracy_and_psr_gate() {
    let (len, true_delay) = (8_192_usize, 17.35_f64);
    let sig = |t: f64| -> f64 {
        let lcg = ((t.floor() as i64).wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1)) as u64;
        let pseudo = ((lcg >> 33) as f64 / (1_u64 << 31) as f64) * 2.0 - 1.0;
        let tone = (TAU * 700.0 * t / SR as f64).sin() + 0.5 * (TAU * 1_900.0 * t / SR as f64).sin();
        0.35 * pseudo + 0.12 * tone
    };
    let (mut reference, mut target) = (vec![0.0_f32; len], vec![0.0_f32; len]);
    for i in 0..len {
        let t = i as f64;
        reference[i] = sig(t) as f32;
        let td = t - true_delay;
        if td >= 0.0 {
            let i0 = td.floor() as usize;
            let frac = td - i0 as f64;
            target[i] = (sig(i0 as f64) * (1.0 - frac) + sig((i0 + 1) as f64) * frac) as f32;
        }
    }

    let rep = sync_multicam_audio(&MulticamSyncRequest {
        reference,
        target,
        config: MulticamSyncConfig { sample_rate: SR, min_psr: DEFAULT_MIN_PSR, ..MulticamSyncConfig::default() },
    }).expect("multicam sync");
    assert!(rep.accepted);
    assert_eq!(rep.status, MulticamSyncStatus::Accepted);
    assert!(rep.psr >= DEFAULT_MIN_PSR, "psr {} < {DEFAULT_MIN_PSR}", rep.psr);
    assert!((rep.offset_samples - true_delay).abs() < 0.25, "offset {} vs {true_delay}", rep.offset_samples);

    let silent = sync_multicam_audio(&MulticamSyncRequest {
        reference: vec![0.0; 1_024],
        target: vec![0.0; 1_024],
        config: MulticamSyncConfig::default(),
    }).expect("silent sync");
    assert!(!silent.accepted);
    assert_eq!(silent.status, MulticamSyncStatus::Silent);
}

#[test]
fn m23_2_lut_cube_tetrahedral_accuracy_wgsl_and_gamut() {
    validate_lut_tetrahedral_cie_wgsl().expect("LUT tetrahedral WGSL validates");
    let lut = identity_cube_3d(5);
    let parsed = CubeLutDocument::parse_cube(&lut.to_cube_string().expect("serialize cube")).expect("reparse cube");
    assert_eq!((parsed.kind, parsed.size), (CubeLutKind::Lut3D, 5));

    for p in [[0.0, 0.0, 0.0], [0.17, 0.43, 0.81], [0.33, 0.67, 0.12], [0.5, 0.5, 0.5], [0.91, 0.24, 0.68], [1.0, 1.0, 1.0]] {
        let out = parsed.sample_tetrahedral_3d(p);
        for c in 0..3 {
            let err = (out[c] - p[c]).abs();
            assert!(err <= 1e-5, "channel {c} err {err} > 1e-5 for {p:?}");
        }
    }

    // Wide-gamut LUT output triggers Rec.709 gamut violation counting.
    let mut wide = identity_cube_3d(2);
    wide.data[1] = [1.35, -0.20, 0.05];
    let rep = run_lut_cube_cie(&LutCubeCieRequest {
        cube_text: wide.to_cube_string().expect("serialize wide"),
        samples: vec![[0.5, 0.5, 0.5], [1.0, 0.0, 0.0]],
        input_is_srgb: false,
    }).expect("run lut cube cie");
    assert_eq!((rep.histogram.bins, rep.histogram.total_samples), (CIE_HIST_DIM, 2));
    assert!(rep.histogram.rec709_violations >= 1);
}

#[test]
fn m23_3_gyro_stabilize_reduces_jitter_and_clamps_zoom() {
    let samples: Vec<GyroSample> = (0..60_usize)
        .map(|i| {
            let t = i as f64 / 30.0;
            GyroSample { wx: 0.03 + 0.45 * (TAU * 6.0 * t).sin(), wy: 0.20 * (TAU * 4.5 * t).cos(), wz: 0.10 * (TAU * 5.0 * t).sin(), dt_sec: 1.0 / 30.0 }
        })
        .collect();
    let cfg = GyroStabilizeConfig { smoother: GyroSmootherKind::SavitzkyGolay2, sg_window: 7, max_zoom: 1.25, ..GyroStabilizeConfig::default() };
    let rep = run_gyro_stabilize(&samples, &cfg).expect("gyro stabilize SG2");
    assert_eq!(rep.frames.len(), samples.len());
    assert!(rep.auto_zoom >= 1.0 && rep.auto_zoom <= cfg.max_zoom + 1e-9);
    let raw_q: Vec<UnitQuat> = rep.frames.iter().map(|f| f.raw_quat).collect();
    let smooth_q: Vec<UnitQuat> = rep.frames.iter().map(|f| f.smooth_quat).collect();
    assert!(ang_vel_variance(&smooth_q) < ang_vel_variance(&raw_q));

    let irls_cfg = GyroStabilizeConfig { smoother: GyroSmootherKind::IrlsTripodLock, ..cfg };
    let irls_rep = run_gyro_stabilize(&samples, &irls_cfg).expect("gyro stabilize IRLS");
    assert!(irls_rep.auto_zoom >= 1.0 && irls_rep.auto_zoom <= irls_cfg.max_zoom + 1e-9);
}

#[test]
fn m23_4_dynamic_eq_deesser_stft_snr_and_no_denormals() {
    let samples: Vec<f32> = (0..8_192_usize)
        .map(|i| {
            let t = i as f64 / SR as f64;
            let hum = 0.04 * (TAU * 180.0 * t).sin() + 0.03 * (TAU * 3_200.0 * t).sin();
            let speech = if (2_048..6_144).contains(&i) {
                0.40 * (TAU * 1_000.0 * t).sin() + 0.35 * (TAU * 6_500.0 * t).sin()
            } else { 0.0 };
            (hum + speech) as f32
        })
        .collect();
    let snr_in = 20.0 * (rms_f32(&samples[2_560..5_632]) / rms_f32(&samples[..1_536]).max(1e-9)).log10();

    let rep = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples,
        sample_rate: SR,
        eq_bands: vec![DynamicEqBandConfig { freq_hz: 1_000.0, threshold_db: -24.0, max_cut_db: 12.0, ..DynamicEqBandConfig::default() }],
        deesser: SplitDeEsserConfig::default(),
        isolate: DialogueIsolateConfig { enabled: true, over_subtraction_alpha: 2.5, spectral_floor_beta: 0.001, noise_profile_frames: 6 },
    }).expect("dynamic eq isolate");

    assert!(rep.eq_max_reduction_db[0] > 0.0 && rep.deesser_max_reduction_db > 0.0);
    assert!(rep.effective_spectral_floor_beta >= MIN_SPECTRAL_FLOOR_BETA);
    assert!(rep.stft_frames_processed > 0);
    let snr_out = 20.0 * (rms_f32(&rep.output[2_560..5_632]) / rms_f32(&rep.output[..1_536]).max(1e-9)).log10();
    assert!(snr_out > snr_in, "SNR must improve: {snr_out:.2} <= {snr_in:.2} dB");
    assert!(rep.output.iter().all(|&s| s.is_finite() && (s == 0.0 || (s as f64).abs() >= DENORMAL_FLUSH_THRESHOLD)));
}

#[test]
fn m23_5_caption_compliance_netflix_devanagari_arabic_bidi() {
    let dev = "क्षत्रिय ज्ञान और प्रतीक्षा ज़रूरी है";
    assert!(segment_grapheme_clusters(dev).iter().any(|c| c.contains('\u{094D}') && c.chars().count() >= 3));
    assert!(wrap_lines_grapheme_safe(dev, 14).iter().all(|l| !l.starts_with('\u{094D}') && !l.ends_with('\u{094D}')));
    let isolated = isolate_arabic_bidi("مرحبا CapStudio 2026");
    assert!(isolated.contains(BIDI_FSI) && isolated.contains(BIDI_PDI));

    let rep = validate_and_fix_captions(&CaptionComplianceRequest {
        standard: CaptionStandard::NetflixTimedText,
        fps: 24.0,
        cues: vec![
            CaptionCue { index: 1, start_ms: 0.0, end_ms: 400.0, text: "Too short".into() },
            CaptionCue { index: 2, start_ms: 1_200.0, end_ms: 3_000.0, text: dev.into() },
            CaptionCue { index: 3, start_ms: 3_250.0, end_ms: 5_000.0, text: "مرحبا CapStudio 2026".into() },
        ],
        shot_changes_ms: vec![1_300.0],
        cps_latin_override: None,
        cps_cjk_indic_override: None,
        auto_fix: true,
    }).expect("caption compliance");
    assert_eq!((rep.standard, rep.total_cues), (CaptionStandard::NetflixTimedText, 3));
    assert!(rep.fixed_cues[0].end_ms - rep.fixed_cues[0].start_ms >= 20.0 * (1000.0 / 24.0) - 0.1);
    assert!(rep.fixed_cues[2].text.contains(BIDI_FSI) && rep.fixed_cues[2].text.contains(BIDI_PDI));
    assert!(rep.error_count >= 1);
}
