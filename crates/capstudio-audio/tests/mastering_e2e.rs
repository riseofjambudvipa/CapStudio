// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for 2-pass EBU R128 loudness mastering,
//! 5 ms lookahead true-peak brickwall limiting, and sidechain BGM auto-ducking.

use std::f64::consts::TAU;

use capstudio_audio::error::AudioError;
use capstudio_audio::mastering::{
    DuckingConfig, LoudnessTarget, apply_lookahead_true_peak_limiter, apply_sidechain_ducking,
    master_loudness_two_pass,
};

const SAMPLE_RATE: u32 = 48_000;
const CEILING_LINEAR_MINUS_1_DBTP: f32 = 0.8913;

/// Generates a synthetic stereo speech/music test signal with harmonics and envelope modulation.
fn synth_speech_music_stereo(seconds: f64, base_amp: f64, include_hot_transients: bool) -> Vec<f32> {
    let frames = (f64::from(SAMPLE_RATE) * seconds) as usize;
    let mut pcm = Vec::with_capacity(frames * 2);
    for n in 0..frames {
        let t = n as f64 / f64::from(SAMPLE_RATE);
        // Speech-like amplitude modulation + musical chord fundamentals.
        let env = 0.65 + 0.35 * (TAU * 2.5 * t).sin();
        let left = env
            * base_amp
            * (0.55 * (TAU * 220.0 * t).sin()
                + 0.30 * (TAU * 660.0 * t).sin()
                + 0.15 * (TAU * 1_760.0 * t).sin());
        let right = env
            * base_amp
            * (0.55 * (TAU * 220.0 * t + 0.3).sin()
                + 0.30 * (TAU * 550.0 * t).sin()
                + 0.15 * (TAU * 1_650.0 * t).sin());

        let transient = if include_hot_transients && (n % 24_000) < 120 {
            let phase = (n % 24_000) as f64 / 120.0;
            0.95 * (TAU * 4.0 * phase).sin()
        } else {
            0.0
        };

        pcm.push((left + transient) as f32);
        pcm.push((right + transient) as f32);
    }
    pcm
}

fn rms_db_slice(stereo_pcm: &[f32], start_frame: usize, end_frame: usize) -> f64 {
    let slice = &stereo_pcm[start_frame * 2..end_frame * 2];
    let mean_sq = slice
        .iter()
        .map(|&s| f64::from(s) * f64::from(s))
        .sum::<f64>()
        / slice.len() as f64;
    20.0 * mean_sq.sqrt().max(1e-12).log10()
}

#[test]
fn two_pass_mastering_hits_youtube_and_podcast_targets_within_quarter_lu_and_brickwall_ceiling() {
    let input = synth_speech_music_stereo(3.0, 0.12, false);

    // YouTube / TikTok / Reels: -14.0 LUFS / -1.0 dBTP
    let (yt_out, yt_report) =
        master_loudness_two_pass(&input, 2, SAMPLE_RATE, LoudnessTarget::YouTubeTikTokReels)
            .expect("master to YouTubeTikTokReels");

    assert_eq!(yt_out.len(), input.len());
    assert!(
        (yt_report.output_lufs - (-14.0)).abs() <= 0.25,
        "expected within ±0.25 LU of -14.0, got {} LUFS",
        yt_report.output_lufs
    );
    assert!(
        yt_report.output_peak_dbtp <= -0.95,
        "expected true peak <= -0.95 dBTP, got {} dBTP",
        yt_report.output_peak_dbtp
    );
    assert!(
        yt_out.iter().all(|&s| s.abs() <= CEILING_LINEAR_MINUS_1_DBTP),
        "found output sample exceeding -1.0 dBTP (0.8913)"
    );

    // Podcast: -16.0 LUFS / -1.0 dBTP
    let (pod_out, pod_report) =
        master_loudness_two_pass(&input, 2, SAMPLE_RATE, LoudnessTarget::Podcast)
            .expect("master to Podcast");

    assert!(
        (pod_report.output_lufs - (-16.0)).abs() <= 0.25,
        "expected within ±0.25 LU of -16.0, got {} LUFS",
        pod_report.output_lufs
    );
    assert!(
        pod_report.output_peak_dbtp <= -0.95,
        "expected true peak <= -0.95 dBTP, got {} dBTP",
        pod_report.output_peak_dbtp
    );
    assert!(
        pod_out
            .iter()
            .all(|&s| s.abs() <= CEILING_LINEAR_MINUS_1_DBTP),
        "found output sample exceeding -1.0 dBTP (0.8913)"
    );

    // Broadcast EBU R128: -23.0 LUFS / -1.0 dBTP
    let (ebu_out, ebu_report) =
        master_loudness_two_pass(&input, 2, SAMPLE_RATE, LoudnessTarget::BroadcastEbuR128)
            .expect("master to BroadcastEbuR128");
    assert!(
        (ebu_report.output_lufs - (-23.0)).abs() <= 0.25,
        "expected within ±0.25 LU of -23.0, got {} LUFS",
        ebu_report.output_lufs
    );
    assert!(ebu_out.iter().all(|&s| s.abs() <= CEILING_LINEAR_MINUS_1_DBTP));
}

#[test]
fn lookahead_brickwall_limiter_clamps_hot_transients_with_zero_overshoot() {
    let input = synth_speech_music_stereo(2.5, 0.20, true);

    let (out, report) =
        master_loudness_two_pass(&input, 2, SAMPLE_RATE, LoudnessTarget::YouTubeTikTokReels)
            .expect("master signal with hot transients");

    assert!(
        report.samples_limited > 0,
        "expected brickwall limiter to engage on hot transients"
    );
    assert!(
        out.iter().all(|&s| s.abs() <= CEILING_LINEAR_MINUS_1_DBTP),
        "brickwall limiter allowed sample above 0.8913"
    );
    assert!(
        report.output_peak_dbtp <= -0.95,
        "true peak exceeded ceiling: {} dBTP",
        report.output_peak_dbtp
    );
}

#[test]
fn sidechain_auto_ducking_attenuates_during_voice_and_recovers_in_silence() {
    let total_frames = (SAMPLE_RATE as usize) * 4; // 4 seconds stereo
    let mut bgm = Vec::with_capacity(total_frames * 2);
    let mut voice = vec![0.0_f32; total_frames * 2];

    for n in 0..total_frames {
        let t = n as f64 / f64::from(SAMPLE_RATE);
        // Steady stereo BGM containing both low-mid (440 Hz) and vocal-band (2200 Hz) content.
        let s = (0.25 * (TAU * 440.0 * t).sin() + 0.20 * (TAU * 2_200.0 * t).sin()) as f32;
        bgm.push(s);
        bgm.push(s);
    }

    // Inject a strong voiceover burst from 1.0s to 2.0s.
    let burst_start = SAMPLE_RATE as usize;
    let burst_end = (SAMPLE_RATE as usize) * 2;
    for n in burst_start..burst_end {
        let t = n as f64 / f64::from(SAMPLE_RATE);
        let v = (0.35 * (TAU * 300.0 * t).sin()) as f32;
        voice[n * 2] = v;
        voice[n * 2 + 1] = v;
    }

    let cfg = DuckingConfig {
        threshold_dbfs: -30.0,
        duck_depth_db: -12.0,
        lookahead_ms: 15.0,
        attack_ms: 20.0,
        hold_ms: 100.0,
        release_ms: 200.0,
        enable_voice_band_carve: true,
    };

    let ducked =
        apply_sidechain_ducking(&bgm, &voice, SAMPLE_RATE, cfg).expect("apply sidechain ducking");
    assert_eq!(ducked.len(), bgm.len());

    // Measure dry vs ducked BGM in:
    // 1. Pre-voice silence: 0.2s..0.7s
    let pre_dry = rms_db_slice(&bgm, 9_600, 33_600);
    let pre_ducked = rms_db_slice(&ducked, 9_600, 33_600);
    assert!(
        (pre_dry - pre_ducked).abs() < 0.2,
        "BGM should remain untouched before voice onset: dry={pre_dry:.2}, ducked={pre_ducked:.2}"
    );

    // 2. Mid voice burst: 1.2s..1.8s (must be attenuated by at least 8 dB)
    let mid_dry = rms_db_slice(&bgm, 57_600, 86_400);
    let mid_ducked = rms_db_slice(&ducked, 57_600, 86_400);
    let attenuation_db = mid_dry - mid_ducked;
    assert!(
        attenuation_db >= 8.0,
        "expected >= 8 dB ducking during voice burst, got {attenuation_db:.2} dB"
    );

    // 3. Post-voice silence recovery: 3.2s..3.8s (must smoothly recover close to dry level)
    let post_dry = rms_db_slice(&bgm, 153_600, 182_400);
    let post_ducked = rms_db_slice(&ducked, 153_600, 182_400);
    assert!(
        (post_dry - post_ducked).abs() < 0.5,
        "expected smooth BGM recovery after voice silence: dry={post_dry:.2}, ducked={post_ducked:.2}"
    );

    // Verify vocal-band 2200 Hz biquad carve provides extra attenuation when enabled vs disabled.
    let cfg_no_carve = DuckingConfig {
        enable_voice_band_carve: false,
        ..cfg
    };
    let ducked_no_carve = apply_sidechain_ducking(&bgm, &voice, SAMPLE_RATE, cfg_no_carve)
        .expect("apply sidechain ducking without carve");
    let mid_no_carve = rms_db_slice(&ducked_no_carve, 57_600, 86_400);
    assert!(
        mid_ducked < mid_no_carve - 0.5,
        "expected 2200 Hz voice-band carve to reduce vocal-band BGM energy further: with={mid_ducked:.2}, without={mid_no_carve:.2}"
    );
}

#[test]
fn negative_cases_reject_empty_mismatched_non_finite_and_out_of_range_inputs() {
    // Empty buffers
    assert!(matches!(
        master_loudness_two_pass(&[], 2, SAMPLE_RATE, LoudnessTarget::YouTubeTikTokReels),
        Err(AudioError::InvalidBufferLayout(_))
    ));
    assert!(matches!(
        apply_sidechain_ducking(&[], &[], SAMPLE_RATE, DuckingConfig::default()),
        Err(AudioError::InvalidBufferLayout(_))
    ));

    // Mismatched channel layout & length inputs
    assert!(matches!(
        master_loudness_two_pass(
            &[0.1, 0.2, 0.3],
            2,
            SAMPLE_RATE,
            LoudnessTarget::YouTubeTikTokReels
        ),
        Err(AudioError::InvalidBufferLayout(_))
    ));
    assert!(matches!(
        apply_sidechain_ducking(
            &[0.1, 0.1, 0.1, 0.1],
            &[0.1, 0.1],
            SAMPLE_RATE,
            DuckingConfig::default()
        ),
        Err(AudioError::InvalidBufferLayout(_))
    ));
    assert!(matches!(
        apply_sidechain_ducking(
            &[0.1, 0.1, 0.1],
            &[0.1, 0.1, 0.1],
            SAMPLE_RATE,
            DuckingConfig::default()
        ),
        Err(AudioError::InvalidBufferLayout(_))
    ));

    // NaN / Inf samples
    assert!(matches!(
        master_loudness_two_pass(
            &[0.1, f32::NAN, 0.1, 0.1],
            2,
            SAMPLE_RATE,
            LoudnessTarget::Podcast
        ),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        master_loudness_two_pass(
            &[0.1, f32::INFINITY, 0.1, 0.1],
            2,
            SAMPLE_RATE,
            LoudnessTarget::Podcast
        ),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        apply_lookahead_true_peak_limiter(&mut [0.1, f32::NEG_INFINITY], 2, SAMPLE_RATE, -1.0),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        apply_sidechain_ducking(
            &[0.1, f32::NAN],
            &[0.1, 0.1],
            SAMPLE_RATE,
            DuckingConfig::default()
        ),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        apply_sidechain_ducking(
            &[0.1, 0.1],
            &[f32::INFINITY, 0.1],
            SAMPLE_RATE,
            DuckingConfig::default()
        ),
        Err(AudioError::InvalidArgument(_))
    ));

    // Out-of-range LUFS targets and true-peak ceilings
    let valid_pcm = vec![0.1_f32; 2_000];
    for bad_target in [
        LoudnessTarget::Custom {
            target_lufs: -80.0,
            true_peak_ceiling_dbtp: -1.0,
        },
        LoudnessTarget::Custom {
            target_lufs: 0.5,
            true_peak_ceiling_dbtp: -1.0,
        },
        LoudnessTarget::Custom {
            target_lufs: f64::NAN,
            true_peak_ceiling_dbtp: -1.0,
        },
        LoudnessTarget::Custom {
            target_lufs: -14.0,
            true_peak_ceiling_dbtp: 0.5,
        },
        LoudnessTarget::Custom {
            target_lufs: -14.0,
            true_peak_ceiling_dbtp: -20.0,
        },
    ] {
        assert!(matches!(
            master_loudness_two_pass(&valid_pcm, 2, SAMPLE_RATE, bad_target),
            Err(AudioError::InvalidArgument(_))
        ));
    }
}
