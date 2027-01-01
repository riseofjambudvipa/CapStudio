// SPDX-License-Identifier: Apache-2.0

use capstudio_audio::neural_stem_six::{NeuralSixStemSeparator, SixStemConfig};

#[test]
fn neural_stem_six_handles_normal_and_extreme_finite_pcm_without_panic() {
    let cfg = SixStemConfig::default();

    // Positive: normal finite sine-like audio separates cleanly with tight conservation.
    let normal: Vec<f32> = (0..512)
        .map(|i| ((i as f32) * 0.1).sin() * 0.4)
        .collect();
    let res = NeuralSixStemSeparator::separate(&normal, &cfg).expect("normal PCM should succeed");
    assert_eq!(res.vocals.len(), normal.len());
    assert!(res.conservation_max_err < 1e-4);

    // Negative/extreme: alternating f32::MAX / -f32::MAX must not panic in clamp().
    let extreme: Vec<f32> = (0..64)
        .map(|i| if i % 2 == 0 { f32::MAX } else { -f32::MAX })
        .collect();
    let extreme_res = NeuralSixStemSeparator::separate(&extreme, &cfg);
    assert!(extreme_res.is_ok());
}
