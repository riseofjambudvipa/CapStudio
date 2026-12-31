// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for Prompt-to-Mask temporal tracking,
//! SHA-256 R8 alpha strip caching, scene-cut re-keyframing, `0-LSB` bypass,
//! and the SAM 2.1 Hiera-Tiny Apache-2.0 license firewall.

use capstudio_vfx::{
    DEFAULT_PROMPT_MASK_MODEL_ID, PromptMaskTrackConfig, evaluate_prompt_mask_track,
    validate_prompt_mask_model_firewall,
};

#[test]
fn prompt_mask_track_propagates_caches_and_reinvokes_on_scene_cut() {
    let cfg = PromptMaskTrackConfig {
        model_id: DEFAULT_PROMPT_MASK_MODEL_ID.to_owned(),
        license: "Apache-2.0".to_owned(),
        width: 1280,
        height: 720,
        frame_count: 8,
        point_x_norm: 0.5,
        point_y_norm: 0.5,
        positive_prompt: true,
        occlusion_reinvoke_ratio: 0.15,
        guided_radius: 4,
        scene_cut_reset: true,
        bypass: false,
    };
    let report = evaluate_prompt_mask_track(&cfg).expect("valid temporal prompt mask track");
    assert_eq!(report.frame_count, 8);
    assert_eq!(report.oracle_frames_evaluated, 8);
    assert_eq!(report.frames.len(), 8);
    assert!(report.scene_cut_resets >= 1, "expected hard scene-cut reset");
    assert!(report.decoder_invocations >= 2);
    assert_eq!(report.cache_hits_on_replay, 8, "second pass must hit SHA-256 cache 100%");
    assert!(!report.zero_lsb_bypass);
    assert!(report.ram_within_128mib);
    assert_eq!(report.root_alpha_sha256.len(), 64);
}

#[test]
fn prompt_mask_track_honors_zero_lsb_bypass() {
    let cfg = PromptMaskTrackConfig {
        bypass: true,
        ..PromptMaskTrackConfig::default()
    };
    let report = evaluate_prompt_mask_track(&cfg).expect("bypass should succeed");
    assert!(report.zero_lsb_bypass);
    assert_eq!(report.oracle_frames_evaluated, 0);
    assert_eq!(report.decoder_invocations, 0);
    assert!(report.frames.is_empty());
}

#[test]
fn prompt_mask_track_blocks_edgesam_noncommercial_homoglyphs_and_invalid_bounds() {
    assert!(validate_prompt_mask_model_firewall("EdgeSAM", "Apache-2.0").is_err());
    assert!(validate_prompt_mask_model_firewall("edge_sam_tiny", "MIT").is_err());
    assert!(validate_prompt_mask_model_firewall("sam2.1-hiera-tiny", "S-Lab-1.0").is_err());
    assert!(validate_prompt_mask_model_firewall("sam2.1-hiera-tiny", "GPL-3.0").is_err());
    assert!(validate_prompt_mask_model_firewall("sam2.1-hiera-tiny", "CC-BY-NC-4.0").is_err());
    assert!(validate_prompt_mask_model_firewall("s\u{0430}m2.1-hiera-tiny", "Apache-2.0").is_err());

    // RAM overflow (> 128 MiB) must fail closed.
    let huge = PromptMaskTrackConfig {
        width: 2048,
        height: 2048,
        frame_count: 40,
        ..PromptMaskTrackConfig::default()
    };
    assert!(evaluate_prompt_mask_track(&huge).is_err());

    // NaN prompt coordinate must fail closed.
    let nan_pt = PromptMaskTrackConfig {
        point_x_norm: f32::NAN,
        ..PromptMaskTrackConfig::default()
    };
    assert!(evaluate_prompt_mask_track(&nan_pt).is_err());
}
