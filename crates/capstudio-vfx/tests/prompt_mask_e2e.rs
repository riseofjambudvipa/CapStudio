// SPDX-License-Identifier: Apache-2.0
//! End-to-end positive and negative tests for Prompt-to-Mask interactive
//! segmentation, guided-filter edge refinement, bidirectional optical-flow
//! propagation, scene-cut re-invocation, and SHA-256 content-addressed caching.

use capstudio_vfx::{
    AlphaStripMemoryCache, BilateralPromptDecoder, MaskPromptSet, PromptBox, PromptMaskConfig,
    PromptPoint, PromptPointLabel, PropagationConfig, ReinvokeReason, derive_alpha_strip_sha256,
    generate_refined_keyframe_mask, propagate_prompt_masks,
};

#[allow(clippy::too_many_arguments)]
fn make_box_frame(w: u32, h: u32, bx0: u32, by0: u32, bx1: u32, by1: u32, fg: [u8; 3], bg: [u8; 3]) -> Vec<u8> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize * 4;
            let col = if x >= bx0 && x < bx1 && y >= by0 && y < by1 { fg } else { bg };
            out[idx] = col[0];
            out[idx + 1] = col[1];
            out[idx + 2] = col[2];
            out[idx + 3] = 255;
        }
    }
    out
}

#[test]
fn prompt_mask_separates_foreground_and_refines_edges() {
    let w = 64u32;
    let h = 48u32;
    let frame = make_box_frame(w, h, 16, 12, 48, 36, [235, 220, 40], [20, 24, 38]);
    let prompts = MaskPromptSet {
        points: vec![
            PromptPoint {
                x_norm: 0.5,
                y_norm: 0.5,
                label: PromptPointLabel::Foreground,
            },
            PromptPoint {
                x_norm: 0.05,
                y_norm: 0.05,
                label: PromptPointLabel::Background,
            },
        ],
        boxes: vec![PromptBox {
            x_norm: 0.2,
            y_norm: 0.2,
            width_norm: 0.6,
            height_norm: 0.6,
        }],
    };
    let alpha = generate_refined_keyframe_mask(
        &frame,
        w,
        h,
        &prompts,
        &PromptMaskConfig::default(),
        &BilateralPromptDecoder,
    )
    .expect("generate mask");

    let center_alpha = alpha[(24 * w + 32) as usize];
    let corner_alpha = alpha[0];
    assert!(center_alpha >= 230, "foreground center alpha {center_alpha} should be high");
    assert!(corner_alpha <= 15, "background corner alpha {corner_alpha} should be low");
}

#[test]
fn prompt_mask_propagation_handles_scene_cut_and_sha256_cache_hits() {
    let w = 48u32;
    let h = 36u32;
    let f0 = make_box_frame(w, h, 12, 8, 32, 28, [230, 60, 60], [18, 22, 30]);
    let f1 = make_box_frame(w, h, 14, 8, 34, 28, [230, 60, 60], [18, 22, 30]);
    // Hard scene cut on frame 2: bright inverted background
    let f2 = make_box_frame(w, h, 14, 8, 34, 28, [20, 40, 220], [240, 240, 240]);

    let prompts = MaskPromptSet {
        points: vec![PromptPoint {
            x_norm: 0.45,
            y_norm: 0.5,
            label: PromptPointLabel::Foreground,
        }],
        boxes: vec![],
    };
    let media_sha = [0x42u8; 32];
    let frames: Vec<&[u8]> = vec![&f0, &f1, &f2];
    let mut cache = AlphaStripMemoryCache::with_capacity(64);

    let pass1 = propagate_prompt_masks(
        &media_sha,
        &frames,
        w,
        h,
        &prompts,
        &PromptMaskConfig::default(),
        &PropagationConfig::default(),
        &BilateralPromptDecoder,
        &mut cache,
    )
    .expect("pass 1");

    assert_eq!(pass1.frames.len(), 3);
    assert_eq!(pass1.cache_hits, 0);
    assert_eq!(pass1.frames[0].reinvoked, Some(ReinvokeReason::InitialKeyframe));
    assert_eq!(pass1.frames[2].reinvoked, Some(ReinvokeReason::SceneCut));
    assert_eq!(pass1.frames[0].strip.key_hex().len(), 64);

    // Second pass must serve all 3 frames straight from content-addressed SHA-256 cache.
    let pass2 = propagate_prompt_masks(
        &media_sha,
        &frames,
        w,
        h,
        &prompts,
        &PromptMaskConfig::default(),
        &PropagationConfig::default(),
        &BilateralPromptDecoder,
        &mut cache,
    )
    .expect("pass 2");

    assert_eq!(pass2.cache_hits, 3);
    assert_eq!(pass2.reinvocation_count, 0);
    assert_eq!(pass1.frames[0].strip.key_sha256, pass2.frames[0].strip.key_sha256);

    // Changing a single prompt coordinate must change the SHA-256 digest.
    let mut prompts_alt = prompts;
    prompts_alt.points[0].x_norm = 0.55;
    let key_alt = derive_alpha_strip_sha256(
        &media_sha,
        0,
        w,
        h,
        &prompts_alt,
        &PromptMaskConfig::default(),
        "prompt-mask-v1",
    );
    assert_ne!(key_alt, pass1.frames[0].strip.key_sha256);
}

#[test]
fn prompt_mask_rejects_invalid_inputs_fail_closed() {
    let w = 16u32;
    let h = 16u32;
    let frame = vec![128u8; (w * h * 4) as usize];
    let empty_prompts = MaskPromptSet {
        points: vec![],
        boxes: vec![],
    };
    assert!(
        generate_refined_keyframe_mask(
            &frame,
            w,
            h,
            &empty_prompts,
            &PromptMaskConfig::default(),
            &BilateralPromptDecoder
        )
        .is_err()
    );

    let nan_prompts = MaskPromptSet {
        points: vec![PromptPoint {
            x_norm: f32::NAN,
            y_norm: 0.5,
            label: PromptPointLabel::Foreground,
        }],
        boxes: vec![],
    };
    assert!(
        generate_refined_keyframe_mask(
            &frame,
            w,
            h,
            &nan_prompts,
            &PromptMaskConfig::default(),
            &BilateralPromptDecoder
        )
        .is_err()
    );

    let bad_prop = PropagationConfig {
        fb_consistency_threshold_px: 0.0,
        ..PropagationConfig::default()
    };
    let mut cache = AlphaStripMemoryCache::with_capacity(8);
    assert!(
        propagate_prompt_masks(
            &[0u8; 32],
            &[&frame],
            w,
            h,
            &MaskPromptSet {
                points: vec![PromptPoint {
                    x_norm: 0.5,
                    y_norm: 0.5,
                    label: PromptPointLabel::Foreground,
                }],
                boxes: vec![],
            },
            &PromptMaskConfig::default(),
            &bad_prop,
            &BilateralPromptDecoder,
            &mut cache
        )
        .is_err()
    );
}
