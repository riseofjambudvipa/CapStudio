// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M21.2 Broadcast Loudness Compliance Engine
//! (ITU-R BS.1770-5, EBU R 128 v5.0 / Tech 3341-3342, ATSC A/85:2026-07).

use std::f32::consts::TAU;

use capstudio_audio::{
    AudioError, BroadcastLoudnessProfile, DialogueSpanMs, LoudnessComplianceConfig,
    LoudnessViolationKind, SILENCE_LUFS_SENTINEL, apply_gain_db_in_place, audit_broadcast_loudness,
};

fn stereo_sine(sample_rate: u32, seconds: f32, freq_hz: f32, amp: f32) -> Vec<f32> {
    let frames = (sample_rate as f32 * seconds) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    for n in 0..frames {
        let s = (TAU * freq_hz * n as f32 / sample_rate as f32).sin() * amp;
        out.push(s);
        out.push(s);
    }
    out
}

#[test]
fn ebu_r128_broadcast_and_short_form_detect_violations_and_pass_after_gain_trim() {
    // 4 seconds of stereo 1 kHz sine at -12 dBFS (~ -12 LUFS, too loud for EBU R 128 -23 LUFS).
    let mut pcm = stereo_sine(48_000, 4.0, 1_000.0, 0.25);

    let cfg_s1 = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::EbuR128ShortForm,
        dialogue_spans_ms: Vec::new(),
    };
    let hot = audit_broadcast_loudness(&pcm, 2, 48_000, &cfg_s1).expect("audit hot signal");
    assert!(!hot.compliant);
    assert!(!hot.is_silent);
    assert!(hot.lra_unstable, "4s clip must flag lra_unstable (<60s)");
    assert!(
        hot.violations
            .iter()
            .any(|v| v.kind == LoudnessViolationKind::IntegratedTooLoud)
    );
    assert!(
        hot.violations
            .iter()
            .any(|v| v.kind == LoudnessViolationKind::ShortTermMaxExceeded),
        "R 128 s1 must flag 3s short-term > -18 LUFS"
    );
    assert!(hot.recommended_gain_db < -8.0);

    // Apply recommended gain and re-audit against strict EBU R 128 broadcast (-23.0 ±0.5 LU).
    apply_gain_db_in_place(&mut pcm, hot.recommended_gain_db).expect("apply gain");
    let cfg_ebu = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::EbuR128Broadcast,
        dialogue_spans_ms: Vec::new(),
    };
    let trimmed = audit_broadcast_loudness(&pcm, 2, 48_000, &cfg_ebu).expect("audit trimmed");
    assert!(
        trimmed.compliant,
        "trimmed clip should pass EBU R 128: {:?}",
        trimmed.violations
    );
    assert!((trimmed.integrated_lufs - (-23.0)).abs() <= 0.5);
    assert!(trimmed.true_peak_dbtp <= -1.0);
    assert!(trimmed.max_short_term_lufs <= -18.0);
}

#[test]
fn atsc_a85_dialogue_gating_governs_compliance_and_flags_true_peak_ceiling() {
    // 4 seconds stereo at 48 kHz:
    // - 0..2s: quiet ambience (-34 dBFS)
    // - 2..4s: dialogue segment tuned right around -24 LKFS (amp ~ 0.063)
    let sr = 48_000_u32;
    let mut pcm = stereo_sine(sr, 2.0, 440.0, 0.02);
    pcm.extend_from_slice(&stereo_sine(sr, 2.0, 1_000.0, 0.063));

    // Without dialogue spans, integrated loudness is pulled quieter by the ambience.
    let cfg_no_spans = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::AtscA85Broadcast,
        dialogue_spans_ms: Vec::new(),
    };
    let rep_no_spans = audit_broadcast_loudness(&pcm, 2, sr, &cfg_no_spans).expect("no spans");
    assert!(rep_no_spans.dialogue_gated_lkfs.is_none());

    // With overlapping dialogue spans covering [2000..4000] ms, spans merge cleanly and govern ATSC A/85.
    let cfg_dialogue = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::AtscA85Broadcast,
        dialogue_spans_ms: vec![
            DialogueSpanMs {
                start_ms: 2_000,
                end_ms: 3_200,
            },
            DialogueSpanMs {
                start_ms: 2_800,
                end_ms: 4_000,
            },
        ],
    };
    let rep_dialogue = audit_broadcast_loudness(&pcm, 2, sr, &cfg_dialogue).expect("with spans");
    let gated = rep_dialogue
        .dialogue_gated_lkfs
        .expect("dialogue_gated_lkfs populated");
    assert!((rep_dialogue.governing_loudness_lufs - gated).abs() < 1e-9);
    assert!(
        gated > rep_no_spans.integrated_lufs,
        "dialogue-gated LKFS ({gated}) should exceed full-mix ({})",
        rep_no_spans.integrated_lufs
    );
    assert!(
        rep_dialogue.compliant,
        "ATSC A/85 dialogue-gated clip should pass: {:?}",
        rep_dialogue.violations
    );

    // Inject a hot transient peak (> -2.0 dBTP) and confirm TruePeakExceeded fires.
    let mut hot_peak = pcm.clone();
    hot_peak[1_000] = 0.95;
    hot_peak[1_001] = 0.95;
    let rep_peak = audit_broadcast_loudness(&hot_peak, 2, sr, &cfg_dialogue).expect("hot peak");
    assert!(!rep_peak.compliant);
    assert!(
        rep_peak
            .violations
            .iter()
            .any(|v| v.kind == LoudnessViolationKind::TruePeakExceeded)
    );
}

#[test]
fn digital_silence_emits_json_safe_minus_120_sentinel_without_inf_or_nan() {
    let silence = vec![0.0_f32; 48_000 * 2];
    let cfg = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::YouTubeStreaming,
        dialogue_spans_ms: Vec::new(),
    };
    let rep = audit_broadcast_loudness(&silence, 2, 48_000, &cfg).expect("audit silence");

    assert!(rep.is_silent);
    assert!(!rep.compliant);
    assert_eq!(rep.integrated_lufs, SILENCE_LUFS_SENTINEL);
    assert_eq!(rep.governing_loudness_lufs, SILENCE_LUFS_SENTINEL);
    assert_eq!(rep.max_short_term_lufs, SILENCE_LUFS_SENTINEL);
    assert_eq!(rep.max_momentary_lufs, SILENCE_LUFS_SENTINEL);
    assert_eq!(rep.true_peak_dbtp, SILENCE_LUFS_SENTINEL);
    assert_eq!(rep.sample_peak_dbfs, SILENCE_LUFS_SENTINEL);
    assert_eq!(rep.lra_lu, 0.0);
    assert_eq!(rep.recommended_gain_db, 0.0);
    assert_eq!(rep.violations.len(), 1);
    assert_eq!(rep.violations[0].kind, LoudnessViolationKind::DigitalSilence);

    // Verify every floating-point field is finite (100% JSON-safe, zero NaN/Inf).
    assert!(rep.integrated_lufs.is_finite());
    assert!(rep.governing_loudness_lufs.is_finite());
    assert!(rep.max_short_term_lufs.is_finite());
    assert!(rep.max_momentary_lufs.is_finite());
    assert!(rep.true_peak_dbtp.is_finite());
    assert!(rep.sample_peak_dbfs.is_finite());
    assert!(rep.lra_lu.is_finite());
    assert!(rep.recommended_gain_db.is_finite());
}

#[test]
fn podcast_and_youtube_presets_compute_stable_lra_flag_over_60_seconds() {
    // 61 seconds at 8 kHz mono (488,000 samples — fast to run, >= 60s so lra_unstable == false).
    let sr = 8_000_u32;
    let total_frames = (sr as usize) * 61;
    let mut mono = Vec::with_capacity(total_frames);
    for n in 0..total_frames {
        // Alternate quiet and medium level every 5 seconds to create measurable LRA.
        let amp = if (n / (sr as usize * 5)).is_multiple_of(2) {
            0.05_f32
        } else {
            0.20_f32
        };
        mono.push((TAU * 1_000.0 * n as f32 / sr as f32).sin() * amp);
    }

    let cfg = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::PodcastVoice,
        dialogue_spans_ms: Vec::new(),
    };
    let rep = audit_broadcast_loudness(&mono, 1, sr, &cfg).expect("audit 61s podcast");
    assert!(!rep.lra_unstable, "61s audio must have lra_unstable == false");
    assert!(rep.duration_ms >= 60_000);
    assert!(rep.lra_lu > 1.0, "alternating levels must produce LRA > 1 LU, got {}", rep.lra_lu);
    assert!(rep.integrated_lufs.is_finite());
}

#[test]
fn fail_closed_rejects_nan_inf_bad_spans_and_invalid_buffer_layouts() {
    let cfg = LoudnessComplianceConfig::default();

    // NaN sample rejected
    let mut with_nan = vec![0.0_f32; 4_800];
    with_nan[123] = f32::NAN;
    assert!(matches!(
        audit_broadcast_loudness(&with_nan, 2, 48_000, &cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // +Inf sample rejected
    let mut with_inf = vec![0.0_f32; 4_800];
    with_inf[42] = f32::INFINITY;
    assert!(matches!(
        audit_broadcast_loudness(&with_inf, 2, 48_000, &cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // Inverted dialogue span rejected
    let bad_span_cfg = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::AtscA85Broadcast,
        dialogue_spans_ms: vec![DialogueSpanMs {
            start_ms: 500,
            end_ms: 500,
        }],
    };
    let valid_1s = vec![0.05_f32; 48_000 * 2];
    assert!(matches!(
        audit_broadcast_loudness(&valid_1s, 2, 48_000, &bad_span_cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // Out-of-bounds dialogue span rejected
    let oob_span_cfg = LoudnessComplianceConfig {
        profile: BroadcastLoudnessProfile::AtscA85Broadcast,
        dialogue_spans_ms: vec![DialogueSpanMs {
            start_ms: 500,
            end_ms: 2_500,
        }],
    };
    assert!(matches!(
        audit_broadcast_loudness(&valid_1s, 2, 48_000, &oob_span_cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // Invalid sample rate / channel count / buffer alignment rejected
    assert!(matches!(
        audit_broadcast_loudness(&valid_1s, 2, 0, &cfg),
        Err(AudioError::InvalidSampleRate(0))
    ));
    assert!(matches!(
        audit_broadcast_loudness(&[0.1, 0.2, 0.3], 2, 48_000, &cfg),
        Err(AudioError::InvalidBufferLayout(_))
    ));
}
