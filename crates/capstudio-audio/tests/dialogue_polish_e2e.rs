// SPDX-License-Identifier: Apache-2.0

use std::f32::consts::TAU;

use capstudio_audio::{
    DialoguePolishConfig, MAX_PARCOR_STABILITY, fit_room_tone_ar_model, polish_dialogue_mono,
    synthesize_room_tone_ar,
};

#[test]
fn bypass_returns_bit_exact_dialogue_samples() {
    let pcm: Vec<f32> = (0..4_800)
        .map(|i| (TAU * 300.0 * i as f32 / 48_000.0).sin() * 0.15)
        .collect();
    let cfg = DialoguePolishConfig {
        wet_mix: 0.0,
        ..DialoguePolishConfig::default()
    };
    let (out, rep) = polish_dialogue_mono(&pcm, 48_000, &cfg).expect("bypass ok");
    assert!(rep.bit_exact_bypass);
    assert_eq!(out, pcm);
}

#[test]
fn dialogue_agc_levels_quiet_speech_suppresses_clicks_and_protects_silence() {
    let sr = 48_000_u32;
    let mut pcm = vec![0.0_f32; sr as usize]; // 1.0 s total
    // 0.0..0.5s: quiet speech (~ -28 LUFS) with a sharp mouth-click impulse.
    for (i, sample) in pcm.iter_mut().enumerate().take(24_000) {
        *sample = (TAU * 220.0 * i as f32 / sr as f32).sin() * 0.04;
    }
    pcm[10_000] = 0.65;
    pcm[10_001] = -0.55;
    // 0.5..0.75s: very quiet room tone (-58 dBFS).
    for (i, sample) in pcm.iter_mut().enumerate().take(36_000).skip(24_000) {
        *sample = ((i as f32 * 0.37).sin()) * 0.001;
    }
    // 0.75..1.0s: digital zero dead air (should be filled by AR(12) room tone).

    let cfg = DialoguePolishConfig::default();
    let (out, rep) = polish_dialogue_mono(&pcm, sr, &cfg).expect("polish ok");
    assert!(!rep.bit_exact_bypass);
    assert!(rep.output_lufs > rep.input_lufs + 3.0, "AGC must boost quiet dialogue");
    assert!(rep.clicks_suppressed >= 1, "mouth-click impulse must be detected");
    assert!(rep.max_silence_gain_delta_db <= 0.5, "silence floor must not pump");
    assert!(rep.room_tone_model.is_some());
    // Dead air region must now contain low-level room tone (non-zero, non-clipping).
    let dead_air_peak = out[38_000..46_000].iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
    assert!(dead_air_peak > 1e-5 && dead_air_peak < 0.05);
}

#[test]
fn levinson_durbin_ar_room_tone_is_strictly_stable_and_deterministic() {
    let excerpt: Vec<f32> = (0..1_024)
        .map(|i| ((i as f32 * 0.13).sin() * 0.004) + ((i as f32 * 0.41).cos() * 0.002))
        .collect();
    let model = fit_room_tone_ar_model(&excerpt, 16).expect("fit ar16");
    assert_eq!(model.order, 16);
    assert!(model.max_parcor <= MAX_PARCOR_STABILITY);
    let a = synthesize_room_tone_ar(&model, 2_048, 64, 777).expect("synth a");
    let b = synthesize_room_tone_ar(&model, 2_048, 64, 777).expect("synth b");
    assert_eq!(a, b, "room-tone synthesis must be bit-deterministic");
    assert!(a.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
}
