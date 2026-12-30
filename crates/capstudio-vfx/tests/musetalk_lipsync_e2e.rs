// SPDX-License-Identifier: Apache-2.0

use capstudio_vfx::{
    MouthRoiBox, MuseTalkLipSyncConfig, MuseTalkModelKind, analyze_audio_mouth_states,
    apply_musetalk_lipsync_rgba8, validate_musetalk_license,
};

fn voiced_sine_pcm(samples: usize, sample_rate: f32, freq_hz: f32, amp: f32) -> Vec<f32> {
    (0..samples)
        .map(|i| {
            let t = i as f32 / sample_rate;
            (2.0 * std::f32::consts::PI * freq_hz * t).sin() * amp
        })
        .collect()
}

#[test]
fn musetalk_lipsync_synthesizes_inside_roi_and_preserves_outside_pixels() {
    let config = MuseTalkLipSyncConfig {
        frame_width: 32,
        frame_height: 32,
        fps: 25.0,
        sample_rate_hz: 16_000,
        blend_strength: 0.9,
        model_kind: MuseTalkModelKind::MuseTalk15Apache2,
        ..MuseTalkLipSyncConfig::default()
    };
    let roi = MouthRoiBox {
        x: 8,
        y: 12,
        width: 16,
        height: 10,
    };
    let frame = vec![200u8; 32 * 32 * 4];
    let audio = voiced_sine_pcm(640, 16_000.0, 220.0, 0.45);

    let states = analyze_audio_mouth_states(&audio, &config).expect("audio analysis must succeed");
    assert_eq!(states.len(), 1);
    assert!(states[0].is_speech_active);
    assert!(states[0].mouth_open_norm > 0.3);

    let report = apply_musetalk_lipsync_rgba8(&frame, roi, &audio, &config)
        .expect("MuseTalk lip-sync must succeed");
    assert!(!report.bypassed_zero_lsb);
    assert!(report.mouth_state.is_speech_active);
    assert_eq!(report.rgba[0..4], frame[0..4], "outside ROI pixels must stay byte-exact");

    let center_idx = (17 * 32 + 16) * 4;
    assert!(
        report.rgba[center_idx + 1] < frame[center_idx + 1],
        "active speech must articulate inner mouth cavity"
    );
}

#[test]
fn musetalk_enforces_zero_lsb_silence_bypass_and_license_firewall() {
    let config = MuseTalkLipSyncConfig {
        frame_width: 16,
        frame_height: 16,
        ..MuseTalkLipSyncConfig::default()
    };
    let roi = MouthRoiBox {
        x: 4,
        y: 6,
        width: 8,
        height: 6,
    };
    let frame = vec![128u8; 16 * 16 * 4];
    let silence = vec![0.0_f32; 640];

    let silent_report = apply_musetalk_lipsync_rgba8(&frame, roi, &silence, &config)
        .expect("silent window must bypass cleanly");
    assert!(silent_report.bypassed_zero_lsb);
    assert_eq!(silent_report.rgba, frame, "0-LSB bypass must preserve every byte");

    assert!(validate_musetalk_license("musetalk-1.5-int8", "Apache-2.0").is_ok());
    assert!(validate_musetalk_license("wav2lip_gan", "Apache-2.0").is_err());
    assert!(validate_musetalk_license("sadtalker-v1", "MIT").is_err());
    assert!(validate_musetalk_license("musetalk-1.5", "GPL-3.0-only").is_err());
    assert!(validate_musetalk_license("musetalk-1.5", "CC-BY-NC-4.0").is_err());

    let bad_roi = MouthRoiBox {
        x: 12,
        y: 12,
        width: 8,
        height: 8,
    };
    assert!(apply_musetalk_lipsync_rgba8(&frame, bad_roi, &silence, &config).is_err());
}
