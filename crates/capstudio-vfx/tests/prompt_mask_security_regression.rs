// SPDX-License-Identifier: Apache-2.0
//! Security regression tests for Prompt-to-Mask cache validation and memory budget bounds.

use capstudio_vfx::{
    AlphaStripMemoryCache, BilateralPromptDecoder, MaskPromptSet, PromptMaskConfig, PromptPoint,
    PromptPointLabel, PropagationConfig, R8AlphaStrip, derive_alpha_strip_sha256,
    propagate_prompt_masks,
};

#[test]
fn alpha_strip_cache_rejects_malformed_strips_preventing_slice_oob() {
    let mut cache = AlphaStripMemoryCache::with_capacity(8);
    let media_sha = [0x11_u8; 32];
    let prompts = MaskPromptSet {
        points: vec![PromptPoint {
            x_norm: 0.5,
            y_norm: 0.5,
            label: PromptPointLabel::Foreground,
        }],
        boxes: vec![],
    };
    let mask_cfg = PromptMaskConfig::default();
    let prop_cfg = PropagationConfig::default();
    let key0 =
        derive_alpha_strip_sha256(&media_sha, 0, 16, 16, &prompts, &mask_cfg, "prompt-mask-v1");

    // Negative test: insert a truncated strip (len 4 instead of 256) — must be ignored by cache.
    cache.insert(R8AlphaStrip {
        width: 16,
        height: 16,
        frame_index: 0,
        data: vec![255; 4],
        key_sha256: key0,
    });
    assert!(cache.get(&key0).is_none());

    // Positive test: propagating 2 valid frames succeeds without OOB panic and populates cache.
    let f0 = vec![128_u8; 16 * 16 * 4];
    let f1 = vec![130_u8; 16 * 16 * 4];
    let report = propagate_prompt_masks(
        &media_sha,
        &[&f0, &f1],
        16,
        16,
        &prompts,
        &mask_cfg,
        &prop_cfg,
        &BilateralPromptDecoder,
        &mut cache,
    )
    .expect("valid propagation");
    assert_eq!(report.frames.len(), 2);
    assert!(cache.get(&key0).is_some());
}
