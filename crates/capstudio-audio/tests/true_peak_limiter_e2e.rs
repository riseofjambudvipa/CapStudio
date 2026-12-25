// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for the M27.3 ITU-R BS.1770-5 4× oversampled polyphase FIR
//! lookahead true-peak brickwall limiter.

use std::f64::consts::{FRAC_PI_4, TAU};

use capstudio_audio::{
    AudioError, TP_SILENCE_FLOOR_DBTP, TruePeakLimiterConfig, apply_bs1770_true_peak_limiter,
    measure_true_peak_4x_bs1770,
};
use ebur128::{EbuR128, Mode};

fn generate_fs_quarter_isp_stereo(sample_rate: u32, frames: usize, sample_peak: f64) -> Vec<f32> {
    // At f = fs/4 and phase = 45 deg, samples hit ±sample_peak while inter-sample
    // true peaks reach ±sample_peak * sqrt(2) (+3.01 dB above sample peak).
    let mut out = Vec::with_capacity(frames * 2);
    let peak_amp = sample_peak * std::f64::consts::SQRT_2;
    for n in 0..frames {
        let s = (peak_amp * (TAU * 0.25 * n as f64 + FRAC_PI_4).sin()) as f32;
        out.push(s);
        out.push(s);
    }
    let _ = sample_rate;
    out
}

fn measure_ebur128_true_peak_dbtp(samples: &[f32], channels: u32, sample_rate: u32) -> f64 {
    let mut meter =
        EbuR128::new(channels, sample_rate, Mode::TRUE_PEAK).expect("create ebur128 meter");
    meter
        .add_frames_f32(samples)
        .expect("feed frames to ebur128");
    let mut max_lin = 0.0_f64;
    for ch in 0..channels {
        let pk = meter.true_peak(ch).expect("read true peak");
        if pk > max_lin {
            max_lin = pk;
        }
    }
    if max_lin <= 1e-24 {
        TP_SILENCE_FLOOR_DBTP
    } else {
        20.0 * max_lin.log10()
    }
}

#[test]
fn fs_quarter_45deg_isp_plus_3_01_dbtp_is_suppressed_below_ceiling() {
    let sample_rate = 48_000;
    let frames = 9_600; // 200 ms
    // Sample peak = 1.0 (0 dBFS) => inter-sample peak = sqrt(2) (+3.01 dBTP)
    let input = generate_fs_quarter_isp_stereo(sample_rate, frames, 1.0);

    let in_tp_fir = measure_true_peak_4x_bs1770(&input, 2).expect("fir input tp");
    let in_tp_ebu = measure_ebur128_true_peak_dbtp(&input, 2, sample_rate);
    assert!(
        in_tp_fir > 2.5 && in_tp_fir < 3.2,
        "expected ~+3.01 dBTP ISP input, got {in_tp_fir:.3} dBTP"
    );
    assert!(
        (in_tp_fir - in_tp_ebu).abs() < 0.25,
        "FIR ({in_tp_fir:.3}) and ebur128 ({in_tp_ebu:.3}) should agree closely"
    );

    let cfg = TruePeakLimiterConfig {
        ceiling_dbtp: -1.0,
        lookahead_ms: 2.0,
        fast_release_ms: 25.0,
        slow_release_ms: 250.0,
    };
    let (output, report) =
        apply_bs1770_true_peak_limiter(&input, sample_rate, 2, &cfg).expect("limit isp");

    assert_eq!(output.len(), input.len());
    assert_eq!(report.total_frames, frames);
    assert!(report.samples_attenuated > 0);
    assert!(report.max_gain_reduction_db > 3.5);

    let out_tp_fir = measure_true_peak_4x_bs1770(&output, 2).expect("fir output tp");
    let out_tp_ebu = measure_ebur128_true_peak_dbtp(&output, 2, sample_rate);
    assert!(
        out_tp_fir <= cfg.ceiling_dbtp + 0.05,
        "FIR output true peak {out_tp_fir:.4} exceeded ceiling + 0.05 ({:.4})",
        cfg.ceiling_dbtp + 0.05
    );
    assert!(
        out_tp_ebu <= cfg.ceiling_dbtp + 0.05,
        "ebur128 output true peak {out_tp_ebu:.4} exceeded ceiling + 0.05 ({:.4})",
        cfg.ceiling_dbtp + 0.05
    );
}

#[test]
fn quiet_minus_12_dbfs_sine_is_bit_transparent_passthrough() {
    let sample_rate = 48_000;
    let frames = 4_800;
    let amp = 10.0_f64.powf(-12.0 / 20.0);
    let mut input = Vec::with_capacity(frames * 2);
    for n in 0..frames {
        let s = (amp * (TAU * 1_000.0 * n as f64 / f64::from(sample_rate)).sin()) as f32;
        input.push(s);
        input.push(-s);
    }

    let cfg = TruePeakLimiterConfig::default(); // -1.0 dBTP ceiling
    let (output, report) =
        apply_bs1770_true_peak_limiter(&input, sample_rate, 2, &cfg).expect("passthrough");

    assert_eq!(report.samples_attenuated, 0);
    assert_eq!(report.max_gain_reduction_db, 0.0);
    assert_eq!(output.len(), input.len());
    for (a, b) in input.iter().zip(output.iter()) {
        assert_eq!(a.to_bits(), b.to_bits(), "expected bit-identical sample");
    }
}

#[test]
fn stereo_link_preserves_interchannel_ratio_during_limiting() {
    let sample_rate = 48_000;
    let frames = 4_800;
    let mut input = Vec::with_capacity(frames * 2);
    for n in 0..frames {
        let carrier = (TAU * 440.0 * n as f64 / f64::from(sample_rate)).sin();
        let left = (1.5 * carrier) as f32;
        let right = (0.3 * carrier) as f32; // exactly 20% of left
        input.push(left);
        input.push(right);
    }

    let cfg = TruePeakLimiterConfig {
        ceiling_dbtp: -1.0,
        ..TruePeakLimiterConfig::default()
    };
    let (output, report) =
        apply_bs1770_true_peak_limiter(&input, sample_rate, 2, &cfg).expect("stereo link");
    assert!(report.samples_attenuated > 0);
    assert!(report.output_true_peak_dbtp <= cfg.ceiling_dbtp + 0.05);

    for frame in output.as_chunks::<2>().0 {
        let l = frame[0];
        let r = frame[1];
        if l.abs() > 1e-3 {
            let ratio = r / l;
            assert!(
                (ratio - 0.2).abs() < 1e-4,
                "stereo link drifted: R/L = {ratio}"
            );
        }
    }
}

#[test]
fn silence_returns_finite_floor_and_empty_buffer_succeeds() {
    let silence = vec![0.0_f32; 512];
    let tp = measure_true_peak_4x_bs1770(&silence, 2).expect("silence tp");
    assert_eq!(tp, TP_SILENCE_FLOOR_DBTP);

    let (out, report) = apply_bs1770_true_peak_limiter(
        &[],
        48_000,
        2,
        &TruePeakLimiterConfig::default(),
    )
    .expect("empty buffer");
    assert!(out.is_empty());
    assert_eq!(report.total_frames, 0);
    assert_eq!(report.samples_attenuated, 0);
    assert_eq!(report.input_true_peak_dbtp, TP_SILENCE_FLOOR_DBTP);
}

#[test]
fn fail_closed_validation_rejects_bad_inputs() {
    let cfg = TruePeakLimiterConfig::default();

    // NaN sample
    assert!(matches!(
        measure_true_peak_4x_bs1770(&[0.0, f32::NAN], 2),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        apply_bs1770_true_peak_limiter(&[0.0, f32::INFINITY], 48_000, 2, &cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // Invalid sample rate
    assert!(matches!(
        apply_bs1770_true_peak_limiter(&[0.0, 0.0], 4_000, 2, &cfg),
        Err(AudioError::InvalidSampleRate(4_000))
    ));
    assert!(matches!(
        apply_bs1770_true_peak_limiter(&[0.0, 0.0], 384_000, 2, &cfg),
        Err(AudioError::InvalidSampleRate(384_000))
    ));

    // Zero channels
    assert!(matches!(
        apply_bs1770_true_peak_limiter(&[0.0, 0.0], 48_000, 0, &cfg),
        Err(AudioError::InvalidChannelCount(0))
    ));

    // Misaligned buffer
    assert!(matches!(
        apply_bs1770_true_peak_limiter(&[0.0, 0.0, 0.0], 48_000, 2, &cfg),
        Err(AudioError::InvalidBufferLayout(_))
    ));

    // Out-of-range ceiling and lookahead
    let bad_cfg = TruePeakLimiterConfig {
        ceiling_dbtp: 1.0,
        ..cfg
    };
    assert!(matches!(
        apply_bs1770_true_peak_limiter(&[0.0, 0.0], 48_000, 2, &bad_cfg),
        Err(AudioError::InvalidArgument(_))
    ));
}
