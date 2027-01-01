// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for voice enhancement sample cap.

use capstudio_audio::{enhance_voice_mono, VoiceEnhanceConfig};

#[test]
fn voice_enhance_accepts_valid_clip_and_rejects_oversized_buffer() {
    let cfg = VoiceEnhanceConfig::default();
    // Positive: short valid mono clip.
    let short_pcm: Vec<f32> = (0..1024).map(|i| (i as f32 * 0.05).sin() * 0.2).collect();
    let (out, report) = enhance_voice_mono(&short_pcm, &cfg).expect("valid voice clip");
    assert_eq!(out.len(), short_pcm.len());
    assert!(report.peak_dbfs.is_finite());

    // Negative: > 2_880_000 samples rejected cleanly before STFT allocation.
    let huge = vec![0.0_f32; 2_880_001];
    assert!(enhance_voice_mono(&huge, &cfg).is_err());
}
