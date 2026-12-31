// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_audio::dubbing_isochrony::{DubbingIsochronyConfig, align_dubbing_isochrony};
use capstudio_audio::{
    DecodedPcm, extract_waveform_peaks, fit_room_tone_ar_model, synthesize_room_tone_ar,
    validate_neural_stem_model,
};

#[test]
fn audio_bounds_nan_and_homoglyph_regressions() {
    // Negative: unbounded waveform bucket_count must be rejected.
    let pcm = DecodedPcm {
        sample_rate: 48_000,
        channels: 1,
        samples: vec![0.1_f32; 480],
    };
    assert!(extract_waveform_peaks(&pcm, 2_000_000).is_err());
    // Positive: normal bucket count works.
    let peaks = extract_waveform_peaks(&pcm, 16).expect("valid peaks");
    assert_eq!(peaks.len(), 16);

    // Negative: NaN in room-tone excerpt must be rejected.
    let mut bad_excerpt = vec![0.01_f32; 128];
    bad_excerpt[10] = f32::NAN;
    assert!(fit_room_tone_ar_model(&bad_excerpt, 8).is_err());

    // Positive + negative num_samples cap in synthesize_room_tone_ar.
    let good_excerpt: Vec<f32> = (0..256).map(|i| ((i as f32) * 0.1).sin() * 0.01).collect();
    let model = fit_room_tone_ar_model(&good_excerpt, 8).expect("valid AR model");
    assert!(synthesize_room_tone_ar(&model, 48_000 * 120, 16, 42).is_err());
    let synth = synthesize_room_tone_ar(&model, 1024, 16, 42).expect("valid synth");
    assert_eq!(synth.len(), 1024);

    // Negative: extreme target_duration_ms in align_dubbing_isochrony must fail cleanly (no Inf/isize::MAX).
    let dub_pcm = vec![0.05_f32; 3200];
    let tiny_cfg = DubbingIsochronyConfig {
        sample_rate: 16_000,
        target_duration_ms: 1e-40,
        ..DubbingIsochronyConfig::default()
    };
    assert!(align_dubbing_isochrony(&dub_pcm, tiny_cfg).is_err());
    let huge_cfg = DubbingIsochronyConfig {
        sample_rate: 16_000,
        target_duration_ms: 1e30,
        ..DubbingIsochronyConfig::default()
    };
    assert!(align_dubbing_isochrony(&dub_pcm, huge_cfg).is_err());

    // Negative: Cyrillic homoglyph bypass attempt in neural stem firewall.
    assert!(validate_neural_stem_model("mm\u{0430}udio-v2", "MIT").is_err());
    // Positive: valid HTDemucs MIT clears firewall.
    assert!(validate_neural_stem_model("htdemucs-ft-int8", "MIT").is_ok());
}
