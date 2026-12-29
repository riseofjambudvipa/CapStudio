// SPDX-License-Identifier: Apache-2.0
//! Positive and negative E2E tests for Next-Gen Vision Apache-2.0 ONNX adapters.

use capstudio_ai_offline::{
    ExecutionProvider, NextGenExecutionBackend, NextGenVisionAdapterConfig,
    NextGenVisionModelKind, OfflineAiError, OnnxSessionManager, SIGLIP2_EMBEDDING_DIM,
    Sam21OnnxAdapter, Siglip2OnnxAdapter, VideoDepthOnnxAdapter, register_nextgen_vision_models,
    sha256_hex,
};

fn cosine_sim_f32_i8(a: &[f32], b: &[i8]) -> f64 {
    let mut dot = 0.0_f64;
    let mut na = 0.0_f64;
    let mut nb = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let xf = f64::from(x);
        let yf = f64::from(y);
        dot += xf * yf;
        na += xf * xf;
        nb += yf * yf;
    }
    dot / (na.sqrt() * nb.sqrt())
}

#[test]
fn siglip2_image_text_embeddings_and_int8_cosine_fidelity() {
    let adapter =
        Siglip2OnnxAdapter::new(NextGenVisionAdapterConfig::for_kind(
            NextGenVisionModelKind::Siglip2BaseInt8,
        ))
        .expect("Apache-2.0 SigLIP 2 adapter initializes");
    assert_eq!(adapter.backend(), NextGenExecutionBackend::DeterministicOfflineFallback);
    assert_eq!(adapter.model_id(), "siglip2-base-patch16-int8");

    let mut frame = vec![0_u8; 8 * 8 * 4];
    for (i, px) in frame.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        px[0] = ((i * 7) % 256) as u8;
        px[1] = ((i * 13) % 256) as u8;
        px[2] = ((i * 29) % 256) as u8;
        px[3] = 255;
    }
    let img_emb = adapter
        .encode_image_rgba(&frame, 8, 8)
        .expect("image embedding succeeds");
    assert_eq!(img_emb.len(), SIGLIP2_EMBEDDING_DIM);
    let norm: f32 = img_emb.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() < 1e-4, "expected unit norm, got {norm}");

    let txt_emb = adapter
        .encode_text("golden hour mountain drone shot")
        .expect("text embedding succeeds");
    assert_eq!(txt_emb.len(), SIGLIP2_EMBEDDING_DIM);

    let int8 = Siglip2OnnxAdapter::quantize_int8_l2(&img_emb).expect("int8 quantization succeeds");
    let sim = cosine_sim_f32_i8(&img_emb, &int8);
    assert!(sim > 0.999, "INT8 quantization cosine fidelity {sim} must exceed 0.999");
}

#[test]
fn sam21_positive_and_negative_point_prompt_masks() {
    let adapter = Sam21OnnxAdapter::new(NextGenVisionAdapterConfig::for_kind(
        NextGenVisionModelKind::Sam21HieraTinyInt8,
    ))
    .expect("Apache-2.0 SAM 2.1 adapter initializes");

    let mut frame = vec![0_u8; 8 * 8 * 4];
    for y in 0..8 {
        for x in 0..8 {
            let off = (y * 8 + x) * 4;
            if (2..=5).contains(&x) && (2..=5).contains(&y) {
                frame[off] = 240;
                frame[off + 1] = 200;
                frame[off + 2] = 40;
            } else {
                frame[off] = 15;
                frame[off + 1] = 20;
                frame[off + 2] = 30;
            }
            frame[off + 3] = 255;
        }
    }

    let pos_mask = adapter
        .segment_from_point(&frame, 8, 8, 0.5, 0.5, true)
        .expect("positive mask succeeds");
    let neg_mask = adapter
        .segment_from_point(&frame, 8, 8, 0.5, 0.5, false)
        .expect("negative mask succeeds");
    assert_eq!(pos_mask.len(), 64);
    assert!(pos_mask[4 * 8 + 4] > pos_mask[0], "subject pixel must score higher than corner");
    assert!(neg_mask[4 * 8 + 4] < neg_mask[0], "negative prompt must invert affinity");
}

#[test]
fn video_depth_temporal_ema_and_scene_cut_reset() {
    let mut adapter = VideoDepthOnnxAdapter::new(
        NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::VideoDepthAnythingSmallInt8),
        0.5,
    )
    .expect("Apache-2.0 Video Depth adapter initializes");

    let dark = vec![20_u8; 4 * 4 * 4];
    let bright = vec![230_u8; 4 * 4 * 4];

    let d0 = adapter
        .estimate_depth_frame(&dark, 4, 4, false)
        .expect("frame 0 depth");
    let d1_smooth = adapter
        .estimate_depth_frame(&bright, 4, 4, false)
        .expect("frame 1 EMA depth");
    let d2_cut = adapter
        .estimate_depth_frame(&bright, 4, 4, true)
        .expect("frame 2 scene cut reset");

    assert!(d1_smooth[0] > d0[0] && d1_smooth[0] < d2_cut[0]);
}

#[test]
fn session_manager_registers_all_three_models_under_128mb_sequential_budget() {
    let mut mgr = OnnxSessionManager::new(128).expect("128 MiB mobile session manager");
    let sha = "a".repeat(64);
    let count = register_nextgen_vision_models(&mut mgr, &sha, &sha, &sha)
        .expect("all 3 Apache-2.0 models register cleanly");
    assert_eq!(count, 3);

    let s1 = mgr
        .acquire_session(NextGenVisionModelKind::Siglip2BaseInt8.model_id(), &[ExecutionProvider::Cpu])
        .expect("SigLIP 2 loads under 128 MiB");
    assert_eq!(s1.reserved_ram_mb, 118);

    let s2 = mgr
        .acquire_session(NextGenVisionModelKind::Sam21HieraTinyInt8.model_id(), &[ExecutionProvider::Cpu])
        .expect("SAM 2.1 evicts SigLIP 2 and loads under 128 MiB");
    assert_eq!(s2.reserved_ram_mb, 96);
    assert!(mgr.active_ram_mb() <= 128);
}

#[test]
fn license_firewall_blocks_noncommercial_models_and_invalid_inputs() {
    for banned in [
        ("mobileclip-s2-int8", "Apache-2.0"),
        ("edgesam-3x-int8", "Apache-2.0"),
        ("depth-anything-v2-large-int8", "CC-BY-NC-4.0"),
        ("video-depth-anything-base-int8", "CC-BY-NC-4.0"),
        ("mmaudio-v2-fp16", "Apache-2.0"),
        ("siglip2-base-patch16-int8", "GPL-3.0"),
    ] {
        let mut cfg = NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::Siglip2BaseInt8);
        cfg.model_id = banned.0.to_string();
        cfg.license_spdx = banned.1.to_string();
        let err = Siglip2OnnxAdapter::new(cfg).expect_err("banned model/license must fail");
        assert!(matches!(err, OfflineAiError::DisallowedLicense { .. }));
    }

    let mut low_ram = NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::Siglip2BaseInt8);
    low_ram.max_ram_mb = 64;
    assert!(matches!(
        Siglip2OnnxAdapter::new(low_ram),
        Err(OfflineAiError::MemoryBudgetExceeded { .. })
    ));

    let adapter = Siglip2OnnxAdapter::new(NextGenVisionAdapterConfig::for_kind(
        NextGenVisionModelKind::Siglip2BaseInt8,
    ))
    .expect("valid adapter");
    assert!(adapter.encode_text("   ").is_err());
    assert!(adapter.encode_image_rgba(&[0_u8; 3], 1, 1).is_err());

    let sam = Sam21OnnxAdapter::new(NextGenVisionAdapterConfig::for_kind(
        NextGenVisionModelKind::Sam21HieraTinyInt8,
    ))
    .expect("valid sam");
    assert!(sam.segment_from_point(&[0_u8; 4], 1, 1, f32::NAN, 0.5, true).is_err());
    assert!(sam.segment_from_point(&[0_u8; 4], 1, 1, 1.5, 0.5, true).is_err());
}

#[test]
fn onnx_file_checksum_verification_fails_closed_on_mismatch() {
    let dir = std::env::temp_dir().join("capstudio_nextgen_vision_onnx_test");
    let _ = std::fs::create_dir_all(&dir);
    let model_file = dir.join("dummy_siglip2.onnx");
    let payload = b"capstudio-test-onnx-weights-payload";
    std::fs::write(&model_file, payload).expect("write temp onnx");

    let mut cfg = NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::Siglip2BaseInt8);
    cfg.model_path = Some(model_file.clone());
    cfg.expected_sha256_hex = Some("0".repeat(64));
    assert!(matches!(
        Siglip2OnnxAdapter::new(cfg.clone()),
        Err(OfflineAiError::IntegrityMismatch { .. })
    ));

    cfg.expected_sha256_hex = Some(sha256_hex(payload));
    assert!(Siglip2OnnxAdapter::new(cfg).is_ok());

    let _ = std::fs::remove_file(&model_file);
    let _ = std::fs::remove_dir(&dir);
}
