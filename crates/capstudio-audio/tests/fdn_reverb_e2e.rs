// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification suite for M25.3 True-Stereo 8-Line Householder FDN Reverb & Early Reflections.

use std::f32::consts::TAU;

use capstudio_audio::fdn_filters::{
    FDN_LINE_COUNT, FDN_OUT_SIGNS_L, FDN_OUT_SIGNS_R, apply_householder_8,
    compute_prime_delay_lengths, is_prime,
};
use capstudio_audio::{
    AudioError, FdnReverbConfig, FdnReverbPreset, FdnReverbProcessor, probe_fdn_reverb_impulse,
    process_fdn_reverb_stereo,
};

#[test]
fn schroeder_t30_rt60_matches_within_10_percent_across_presets_with_zero_denormals() {
    let cases = [
        (FdnReverbPreset::TightRoom, 0.50, 1.5),
        (FdnReverbPreset::StudioPlate, 1.50, 3.5),
        (FdnReverbPreset::ConcertHall, 3.00, 6.5),
    ];

    for (preset, target_rt60, ir_duration_s) in cases {
        let cfg = FdnReverbConfig::from_preset(preset, 48_000);
        let (report, metrics) =
            probe_fdn_reverb_impulse(&cfg, ir_duration_s).expect("impulse probe must succeed");

        assert_eq!(report.sample_rate, 48_000);
        assert!(metrics.monotonic_energy_decay, "{preset:?} EDC must decay monotonically");
        assert_eq!(metrics.non_finite_count, 0, "{preset:?} must emit zero NaN/Inf");
        assert_eq!(metrics.denormal_count, 0, "{preset:?} must emit zero subnormals");

        let rel_err = (metrics.measured_rt60_s - target_rt60).abs() / target_rt60;
        assert!(
            rel_err <= 0.10,
            "{preset:?}: measured RT60 {:.3}s drifted {:.1}% from target {:.2}s (> 10%)",
            metrics.measured_rt60_s,
            rel_err * 100.0,
            target_rt60
        );
        assert!(
            metrics.late_tail_lr_correlation < 0.35,
            "{preset:?}: L/R late-tail correlation {:.3} must be < 0.35",
            metrics.late_tail_lr_correlation
        );
    }
}

#[test]
fn householder_orthogonality_and_mutually_prime_delays_across_sample_rates() {
    // Verify Householder H = I - (2/8) 11^T preserves L2 norm and is an involution (H(Hv) == v).
    let v = [1.2, -0.7, 0.4, 2.1, -1.5, 0.9, -0.3, 0.6];
    let hv = apply_householder_8(&v);
    let hhv = apply_householder_8(&hv);

    let norm_v: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let norm_hv: f64 = hv.iter().map(|x| x * x).sum::<f64>().sqrt();
    assert!((norm_v - norm_hv).abs() < 1e-12, "Householder must preserve L2 norm");
    for i in 0..FDN_LINE_COUNT {
        assert!((hhv[i] - v[i]).abs() < 1e-12, "Householder must be an involution");
    }

    // Verify L/R output readout sign vectors are strictly orthogonal.
    let dot: f64 = FDN_OUT_SIGNS_L
        .iter()
        .zip(FDN_OUT_SIGNS_R.iter())
        .map(|(a, b)| a * b)
        .sum();
    assert!(dot.abs() < 1e-12, "L/R output sign patterns must be orthogonal");

    // Verify mutually prime distinct delay lengths across all standard sample rates.
    for sr in [8_000u32, 44_100, 48_000, 96_000, 192_000] {
        let delays = compute_prime_delay_lengths(sr, 1.0);
        for (i, &d) in delays.iter().enumerate() {
            assert!(is_prime(d), "delay {d} at {sr} Hz must be prime");
            for (j, &other) in delays.iter().enumerate() {
                if i != j {
                    assert_ne!(d, other, "delays must be mutually distinct at {sr} Hz");
                }
            }
        }
    }
}

#[test]
fn bit_exact_dry_passthrough_predelay_and_hf_damping_behavior() {
    // 1. Bit-exact dry passthrough at wet_mix == 0.0.
    let mut dry_cfg = FdnReverbConfig::from_preset(FdnReverbPreset::StudioPlate, 48_000);
    dry_cfg.wet_mix = 0.0;
    let input: Vec<f32> = (0..2048)
        .map(|i| ((i as f32) * 0.037).sin() * 0.65)
        .collect();
    let dry_report = process_fdn_reverb_stereo(&input, &dry_cfg).expect("dry pass");
    assert!(dry_report.dry_passthrough);
    assert_eq!(dry_report.output_pcm.len(), input.len());
    for (i, (&a, &b)) in input.iter().zip(dry_report.output_pcm.iter()).enumerate() {
        assert_eq!(
            a.to_bits(),
            b.to_bits(),
            "sample {i} must be bit-exact passthrough at wet_mix=0.0"
        );
    }

    // 2. Pre-delay enforces exact silent onset before wet signal appears.
    let mut pd_cfg = FdnReverbConfig::from_preset(FdnReverbPreset::TightRoom, 48_000);
    pd_cfg.pre_delay_ms = 50.0; // 2400 samples @ 48 kHz
    pd_cfg.wet_mix = 1.0;
    let mut impulse = vec![0.0f32; 4800 * 2];
    impulse[0] = 1.0;
    impulse[1] = 1.0;
    let pd_report = process_fdn_reverb_stereo(&impulse, &pd_cfg).expect("pre-delay pass");
    assert_eq!(pd_report.pre_delay_samples, 2400);
    for f in 0..2399 {
        assert_eq!(pd_report.output_pcm[f * 2], 0.0);
        assert_eq!(pd_report.output_pcm[f * 2 + 1], 0.0);
    }
    let tail_energy: f32 = pd_report.output_pcm[2400 * 2..]
        .iter()
        .map(|x| x * x)
        .sum();
    assert!(tail_energy > 0.05, "wet energy must emerge after pre-delay");

    // 3. Independent low/high RT60: heavy HF damping attenuates 8 kHz tail far faster than 200 Hz.
    let mut hf_cfg = FdnReverbConfig::from_preset(FdnReverbPreset::StudioPlate, 48_000);
    hf_cfg.rt60_low_s = 2.4;
    hf_cfg.rt60_high_s = 0.25;
    hf_cfg.pre_delay_ms = 0.0;
    hf_cfg.early_level = 0.0;
    hf_cfg.wet_mix = 1.0;
    hf_cfg.mod_depth_ms = 0.0;

    let total_frames = 48_000;
    let burst_frames = 4_800; // 100 ms tone burst followed by 900 ms tail
    let make_burst = |freq_hz: f32| -> Vec<f32> {
        let mut buf = vec![0.0f32; total_frames * 2];
        for n in 0..burst_frames {
            let s = (TAU * freq_hz * n as f32 / 48_000.0).sin() * 0.5;
            buf[n * 2] = s;
            buf[n * 2 + 1] = s;
        }
        buf
    };
    let low_out = process_fdn_reverb_stereo(&make_burst(200.0), &hf_cfg).expect("200 Hz");
    let high_out = process_fdn_reverb_stereo(&make_burst(8_000.0), &hf_cfg).expect("8 kHz");

    let tail_rms = |pcm: &[f32]| -> f64 {
        let slice = &pcm[24_000 * 2..]; // 500ms..1000ms tail
        (slice.iter().map(|&x| f64::from(x) * f64::from(x)).sum::<f64>() / slice.len() as f64)
            .sqrt()
    };
    let low_rms = tail_rms(&low_out.output_pcm);
    let high_rms = tail_rms(&high_out.output_pcm);
    assert!(
        low_rms > high_rms * 5.0,
        "200 Hz tail RMS ({low_rms:.6}) must strongly exceed damped 8 kHz tail RMS ({high_rms:.6})"
    );
}

#[test]
fn streaming_reset_determinism_and_stereo_width_control() {
    let mut cfg = FdnReverbConfig::from_preset(FdnReverbPreset::StudioPlate, 48_000);
    cfg.wet_mix = 1.0;
    cfg.early_level = 0.0;
    cfg.stereo_width = 0.0; // Mono collapse on late tail

    let mut impulse = vec![0.0f32; 4800 * 2];
    impulse[0] = 1.0;
    impulse[1] = 0.5;
    let mono_report = process_fdn_reverb_stereo(&impulse, &cfg).expect("mono width");
    for f in 0..4800 {
        let diff = (mono_report.output_pcm[f * 2] - mono_report.output_pcm[f * 2 + 1]).abs();
        assert!(diff < 1e-6, "stereo_width=0.0 must collapse late tail to mono");
    }

    // Streaming reset() produces bit-identical output on repeated runs.
    let mut proc = FdnReverbProcessor::new(FdnReverbConfig::default()).expect("new proc");
    let run_once = |p: &mut FdnReverbProcessor| -> Vec<(f32, f32)> {
        (0..1024)
            .map(|n| {
                let x = if n == 0 { 1.0 } else { 0.0 };
                p.process_sample_stereo(x, -x)
            })
            .collect()
    };
    let first = run_once(&mut proc);
    proc.reset();
    let second = run_once(&mut proc);
    assert_eq!(first, second, "reset() must restore exact deterministic state");
}

#[test]
fn fail_closed_validation_rejects_invalid_configs_and_buffers() {
    let valid_pcm = vec![0.0f32; 64];

    // Invalid sample rates
    for bad_sr in [0u32, 4_000, 384_000] {
        let cfg = FdnReverbConfig {
            sample_rate: bad_sr,
            ..Default::default()
        };
        assert!(matches!(
            process_fdn_reverb_stereo(&valid_pcm, &cfg),
            Err(AudioError::InvalidSampleRate(_))
        ));
    }

    // Invalid RT60 bounds and non-passive rt60_high > rt60_low
    let bad_rt60 = FdnReverbConfig {
        rt60_low_s: 0.05,
        ..Default::default()
    };
    assert!(process_fdn_reverb_stereo(&valid_pcm, &bad_rt60).is_err());

    let non_passive = FdnReverbConfig {
        rt60_low_s: 1.0,
        rt60_high_s: 2.0,
        ..Default::default()
    };
    assert!(process_fdn_reverb_stereo(&valid_pcm, &non_passive).is_err());

    // Pre-delay out of range & NaN config
    let bad_pd = FdnReverbConfig {
        pre_delay_ms: 300.0,
        ..Default::default()
    };
    assert!(process_fdn_reverb_stereo(&valid_pcm, &bad_pd).is_err());

    let nan_cfg = FdnReverbConfig {
        wet_mix: f64::NAN,
        ..Default::default()
    };
    assert!(process_fdn_reverb_stereo(&valid_pcm, &nan_cfg).is_err());

    // Empty, odd-length, and NaN/Inf PCM buffers
    let ok_cfg = FdnReverbConfig::default();
    assert!(process_fdn_reverb_stereo(&[], &ok_cfg).is_err());
    assert!(process_fdn_reverb_stereo(&[0.0, 0.0, 0.0], &ok_cfg).is_err());
    assert!(process_fdn_reverb_stereo(&[f32::NAN, 0.0], &ok_cfg).is_err());
    assert!(process_fdn_reverb_stereo(&[0.0, f32::INFINITY], &ok_cfg).is_err());
}
