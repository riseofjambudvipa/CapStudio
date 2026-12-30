// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_audio::dubbing_isochrony::{estimate_f0_yin, wsola_time_scale};
use capstudio_audio::dugan_automixer::{DuganAutomixer, DuganAutomixerConfig};
use capstudio_audio::{BeatFeatureVector, MusicRetargetConfig, plan_music_retarget};

#[test]
fn dugan_automixer_short_frame_does_not_panic() {
    let cfg = DuganAutomixerConfig { num_channels: 4, ..DuganAutomixerConfig::default() };
    let mut mixer = DuganAutomixer::new(&cfg).expect("valid 4-ch Dugan mixer");
    let mut short_frame = [0.25_f32, -0.25_f32];
    let gain_sum = mixer.process_frame(&mut short_frame);
    assert!((gain_sum - 1.0).abs() < 1e-6);

    let mut full_frame = [0.5_f32, 0.0, 0.0, 0.0];
    let full_gain = mixer.process_frame(&mut full_frame);
    assert!(full_gain.is_finite() && full_gain > 0.0);
}

#[test]
fn music_retarget_rejects_zero_length_beats_and_accepts_valid() {
    let zero_beats: Vec<BeatFeatureVector> = (0..4)
        .map(|idx| BeatFeatureVector {
            beat_index: idx,
            start_sample: 100,
            end_sample: 100,
            bar_phase: idx % 4,
            chroma: [1.0 / 12.0; 12],
            mfcc: [0.0; 13],
            rms: 0.2,
        })
        .collect();
    let cfg = MusicRetargetConfig::default();
    assert!(plan_music_retarget(&zero_beats, &cfg).is_err());

    let valid_beats: Vec<BeatFeatureVector> = (0..8)
        .map(|idx| BeatFeatureVector {
            beat_index: idx,
            start_sample: idx * 24_000,
            end_sample: (idx + 1) * 24_000,
            bar_phase: idx % 4,
            chroma: [1.0 / 12.0; 12],
            mfcc: [0.0; 13],
            rms: 0.3,
        })
        .collect();
    assert!(plan_music_retarget(&valid_beats, &cfg).is_ok());
}

#[test]
fn dubbing_isochrony_helpers_guard_sample_rate_and_nan() {
    let pcm = vec![0.1_f32; 256];
    assert_eq!(estimate_f0_yin(&pcm, u32::MAX), 0.0);
    assert_eq!(wsola_time_scale(&pcm, u32::MAX, 1.1).len(), pcm.len());
    assert_eq!(wsola_time_scale(&pcm, 48_000, f32::NAN).len(), pcm.len());
}
