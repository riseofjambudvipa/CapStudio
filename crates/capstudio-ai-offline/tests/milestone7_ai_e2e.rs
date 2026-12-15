// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Milestone 7 Wave 1 end-to-end verification tests for:
//! - Fail-closed SPDX model license firewall (Zero-GPL / Zero-NC / Zero-FunASR)
//! - Sequential `<128 MiB` ONNX session orchestrator & SHA-256 manifest verification
//! - 256-dim L2-normalized cosine Agglomerative Hierarchical Clustering (WeSpeaker AHC)
//! - 9:16 Smart Auto-Reframe 1-Euro tracker + deadzone + shot-boundary snap
//! - 60fps 3x3 portrait alpha-matte feathering

use capstudio_ai_offline::{
    AhcDiarizationConfig, AutoReframeConfig, AutoReframeTracker, DeviceTier, ExecutionProvider,
    MOBILE_RAM_CEILING_MB, Milestone7SttModel, Milestone7VisionModel, ModelManifestEntry,
    OfflineAiError, QuantizationKind, SequentialSessionOrchestrator, SpeakerEmbeddingSegment,
    SpdxModelLicenseFirewall, SubjectBoundingBox, WESPEAKER_EMBEDDING_DIM,
    cluster_speaker_embeddings_ahc, feather_portrait_alpha_matte, register_vision_models,
    sha256_hex,
};

fn make_basis_embedding(primary_band: usize, noise_seed: f32) -> Vec<f32> {
    let mut v = vec![0.0f32; WESPEAKER_EMBEDDING_DIM];
    let band_start = (primary_band * 32) % WESPEAKER_EMBEDDING_DIM;
    for i in 0..32 {
        let idx = (band_start + i) % WESPEAKER_EMBEDDING_DIM;
        v[idx] = 1.0 + 0.04 * ((i as f32 * 0.7 + noise_seed).sin());
    }
    for (idx, val) in v.iter_mut().enumerate() {
        *val += 0.015 * ((idx as f32 * 0.31 + noise_seed).cos());
    }
    v
}

fn variance(values: &[f32]) -> f32 {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    values.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / n
}

#[test]
fn spdx_license_firewall_accepts_permissive_and_blocks_copyleft_nc_and_funasr() {
    for ok in ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "CC0-1.0"] {
        assert!(
            SpdxModelLicenseFirewall::is_allowed(ok),
            "expected {ok} to be allowed"
        );
        SpdxModelLicenseFirewall::validate("valid_model", ok).expect("allowed license");
    }

    for blocked in [
        "GPL-2.0",
        "GPL-3.0-only",
        "LGPL-2.1",
        "AGPL-3.0",
        "CC-BY-NC-4.0",
        "CC-BY-NC-SA-4.0",
        "FunASR MODEL_LICENSE",
        "Proprietary",
        "",
    ] {
        assert!(
            !SpdxModelLicenseFirewall::is_allowed(blocked),
            "expected {blocked} to be blocked"
        );
        let err = SpdxModelLicenseFirewall::validate("blocked_model", blocked);
        assert!(matches!(err, Err(OfflineAiError::DisallowedLicense { .. })));
    }

    let mut orch = SequentialSessionOrchestrator::new_mobile();
    let bad_entry = ModelManifestEntry {
        model_id: "funasr_paraformer".to_string(),
        display_name: "FunASR Paraformer".to_string(),
        quantization: QuantizationKind::Int8,
        license_spdx: "FunASR MODEL_LICENSE".to_string(),
        footprint_mb: 48,
        artifact_size_kb: 49_152,
        desktop_only: false,
        sha256_hex: sha256_hex(b"funasr"),
        preferred_providers: vec![ExecutionProvider::Cpu],
    };
    assert!(matches!(
        orch.register_manifest(bad_entry),
        Err(OfflineAiError::DisallowedLicense { .. })
    ));
}

#[test]
fn sequential_orchestrator_enforces_128mb_mobile_gate_sha256_and_single_active_eviction() {
    let mut mobile = SequentialSessionOrchestrator::new_mobile();
    assert_eq!(mobile.device_tier(), DeviceTier::Mobile128Mb);
    assert_eq!(mobile.ram_ceiling_mb(), MOBILE_RAM_CEILING_MB);

    let moonshine_bytes = b"moonshine-tiny-onnx-weights-v1";
    let whisper_tiny_bytes = b"whisper-tiny-int8-onnx-weights-v1";
    let whisper_base_bytes = b"whisper-base-int8-onnx-weights-v1";
    let whisper_turbo_bytes = b"whisper-large-v3-turbo-q4-desktop-weights";
    let wespeaker_bytes = b"wespeaker-voxceleb-resnet34-int8-weights";

    let entries = [
        (Milestone7SttModel::MoonshineTinyOnnx, moonshine_bytes.as_slice()),
        (Milestone7SttModel::WhisperTinyInt8Onnx, whisper_tiny_bytes.as_slice()),
        (Milestone7SttModel::WhisperBaseInt8Onnx, whisper_base_bytes.as_slice()),
        (
            Milestone7SttModel::WhisperLargeV3TurboQ4DesktopOnly,
            whisper_turbo_bytes.as_slice(),
        ),
        (
            Milestone7SttModel::WeSpeakerVoxCelebResNet34Int8,
            wespeaker_bytes.as_slice(),
        ),
    ];
    for (model, bytes) in entries {
        mobile
            .register_manifest(model.manifest_entry(sha256_hex(bytes)))
            .expect("register verified model");
    }

    // Register Apache-2.0 vision models into the same sequential catalog.
    let blazeface_bytes = b"mediapipe-blazeface-int8-weights";
    let movenet_bytes = b"movenet-lightning-int8-weights";
    let selfie_bytes = b"mediapipe-selfie-segmentation-weights";
    register_vision_models(
        &mut mobile,
        &[
            (Milestone7VisionModel::MediaPipeBlazeFaceInt8, sha256_hex(blazeface_bytes)),
            (Milestone7VisionModel::MoveNetLightning, sha256_hex(movenet_bytes)),
            (Milestone7VisionModel::MediaPipeSelfieSegmentation, sha256_hex(selfie_bytes)),
        ],
    )
    .expect("register vision models");

    // Desktop-only Whisper Large v3 Turbo Q4 (~724 MB) MUST be blocked on mobile 128 MiB tier.
    let turbo_err = mobile.load_session(
        Milestone7SttModel::WhisperLargeV3TurboQ4DesktopOnly.model_id(),
        whisper_turbo_bytes,
        &[ExecutionProvider::CoreMl],
    );
    assert!(matches!(
        turbo_err,
        Err(OfflineAiError::MemoryBudgetExceeded {
            required_mb: 724,
            limit_mb: 128,
            ..
        })
    ));

    // Load Moonshine Tiny (~50 MB) first.
    let s1 = mobile
        .load_session(
            Milestone7SttModel::MoonshineTinyOnnx.model_id(),
            moonshine_bytes,
            &[ExecutionProvider::CoreMl, ExecutionProvider::Cpu],
        )
        .expect("load moonshine");
    assert_eq!(s1.provider, ExecutionProvider::CoreMl);
    assert_eq!(s1.evicted_model_id, None);
    assert_eq!(mobile.active_session_count(), 1);
    assert_eq!(mobile.active_ram_mb(), 50);

    // SHA-256 mismatch MUST fail closed and MUST NOT evict the currently active Moonshine session.
    let tamper_err = mobile.load_session(
        Milestone7SttModel::WeSpeakerVoxCelebResNet34Int8.model_id(),
        b"corrupted-wespeaker-weights",
        &[ExecutionProvider::Cpu],
    );
    assert!(matches!(tamper_err, Err(OfflineAiError::IntegrityMismatch { .. })));
    assert_eq!(
        mobile.active_session().map(|s| s.model_id.as_str()),
        Some(Milestone7SttModel::MoonshineTinyOnnx.model_id())
    );

    // Loading WeSpeaker (~7 MB) evicts Moonshine so at most 1 session is active at any time.
    let s2 = mobile
        .load_session(
            Milestone7SttModel::WeSpeakerVoxCelebResNet34Int8.model_id(),
            wespeaker_bytes,
            &[ExecutionProvider::Nnapi],
        )
        .expect("load wespeaker");
    assert_eq!(
        s2.evicted_model_id.as_deref(),
        Some(Milestone7SttModel::MoonshineTinyOnnx.model_id())
    );
    assert_eq!(mobile.active_session_count(), 1);
    assert_eq!(mobile.active_ram_mb(), 7);

    // Loading MediaPipe Selfie Segmentation (~454 KB -> 1 MiB) evicts WeSpeaker.
    let s3 = mobile
        .load_session(
            Milestone7VisionModel::MediaPipeSelfieSegmentation.model_id(),
            selfie_bytes,
            &[ExecutionProvider::Cpu],
        )
        .expect("load selfie segmentation");
    assert_eq!(
        s3.evicted_model_id.as_deref(),
        Some(Milestone7SttModel::WeSpeakerVoxCelebResNet34Int8.model_id())
    );
    assert_eq!(mobile.active_session_count(), 1);
    assert!(mobile.active_ram_mb() <= MOBILE_RAM_CEILING_MB);
    assert_eq!(mobile.eviction_history().len(), 2);

    // Desktop tier with 1024 MiB ceiling CAN load Whisper Large v3 Turbo Q4.
    let mut desktop = SequentialSessionOrchestrator::new_desktop(1_024).expect("desktop orch");
    desktop
        .register_manifest(
            Milestone7SttModel::WhisperLargeV3TurboQ4DesktopOnly
                .manifest_entry(sha256_hex(whisper_turbo_bytes)),
        )
        .expect("register desktop turbo");
    let desk_sess = desktop
        .load_session(
            Milestone7SttModel::WhisperLargeV3TurboQ4DesktopOnly.model_id(),
            whisper_turbo_bytes,
            &[ExecutionProvider::DirectMl],
        )
        .expect("load desktop turbo");
    assert_eq!(desk_sess.reserved_ram_mb, 724);
    assert_eq!(desk_sess.provider, ExecutionProvider::DirectMl);
}

#[test]
fn cosine_ahc_clusters_two_and_three_speakers_and_rejects_dim_mismatch() {
    // 2-speaker alternating conversation (4 segments).
    let two_spk = vec![
        SpeakerEmbeddingSegment { start_ms: 0, end_ms: 1_200, embedding: make_basis_embedding(0, 0.1) },
        SpeakerEmbeddingSegment { start_ms: 1_500, end_ms: 2_800, embedding: make_basis_embedding(3, 0.2) },
        SpeakerEmbeddingSegment { start_ms: 3_000, end_ms: 4_100, embedding: make_basis_embedding(0, 0.5) },
        SpeakerEmbeddingSegment { start_ms: 4_400, end_ms: 5_900, embedding: make_basis_embedding(3, 0.7) },
    ];
    let out2 = cluster_speaker_embeddings_ahc(&two_spk, &AhcDiarizationConfig::default())
        .expect("2-speaker AHC");
    assert_eq!(out2.len(), 4);
    assert_eq!(out2[0].speaker, "Speaker 1");
    assert_eq!(out2[1].speaker, "Speaker 2");
    assert_eq!(out2[2].speaker, "Speaker 1");
    assert_eq!(out2[3].speaker, "Speaker 2");

    // 3-speaker panel discussion (6 segments).
    let three_spk = vec![
        SpeakerEmbeddingSegment { start_ms: 0, end_ms: 1_000, embedding: make_basis_embedding(0, 0.1) },
        SpeakerEmbeddingSegment { start_ms: 1_100, end_ms: 2_000, embedding: make_basis_embedding(2, 0.2) },
        SpeakerEmbeddingSegment { start_ms: 2_100, end_ms: 3_000, embedding: make_basis_embedding(5, 0.3) },
        SpeakerEmbeddingSegment { start_ms: 3_100, end_ms: 4_000, embedding: make_basis_embedding(2, 0.6) },
        SpeakerEmbeddingSegment { start_ms: 4_100, end_ms: 5_000, embedding: make_basis_embedding(0, 0.8) },
        SpeakerEmbeddingSegment { start_ms: 5_100, end_ms: 6_000, embedding: make_basis_embedding(5, 0.9) },
    ];
    let out3 = cluster_speaker_embeddings_ahc(&three_spk, &AhcDiarizationConfig::default())
        .expect("3-speaker AHC");
    assert_eq!(out3[0].speaker_index, 0);
    assert_eq!(out3[1].speaker_index, 1);
    assert_eq!(out3[2].speaker_index, 2);
    assert_eq!(out3[3].speaker_index, 1);
    assert_eq!(out3[4].speaker_index, 0);
    assert_eq!(out3[5].speaker_index, 2);

    // Reject embedding dimension mismatch (128 != 256).
    let bad_dim = vec![SpeakerEmbeddingSegment {
        start_ms: 0,
        end_ms: 500,
        embedding: vec![1.0; 128],
    }];
    assert!(matches!(
        cluster_speaker_embeddings_ahc(&bad_dim, &AhcDiarizationConfig::default()),
        Err(OfflineAiError::InvalidArgument(_))
    ));
}

#[test]
fn auto_reframe_tracker_smooths_jitter_enforces_bounds_and_snaps_on_shot_cut() {
    let cfg = AutoReframeConfig::for_frame(1_920, 1_080);
    let mut tracker = AutoReframeTracker::new(cfg).expect("create tracker");
    let (cw, ch) = tracker.crop_dimensions();
    assert_eq!(ch, 1_080);
    assert_eq!(cw, 608); // 1080 * 9 / 16 rounded

    let dt = 1.0 / 30.0;
    let mut raw_centers = Vec::new();
    let mut crop_centers = Vec::new();

    // 45 frames of a subject slowly drifting right with high-frequency +/- 22px detector jitter.
    for i in 0..45 {
        let base_cx = 700.0 + i as f32 * 3.0;
        let jitter = if i % 2 == 0 { 22.0 } else { -22.0 };
        let raw_cx = base_cx + jitter;
        raw_centers.push(raw_cx);
        let bbox = SubjectBoundingBox {
            x: raw_cx - 80.0,
            y: 340.0,
            width: 160.0,
            height: 220.0,
            confidence: 0.92,
        };
        let crop = tracker.update(Some(&bbox), dt, false).expect("update crop");
        assert!(crop.x + crop.width <= 1_920);
        assert!(crop.y + crop.height <= 1_080);
        crop_centers.push(crop.x as f32 + crop.width as f32 * 0.5);
    }

    // Compute frame-to-frame delta variance: smoothed crop MUST have much lower jitter variance.
    let raw_deltas: Vec<f32> = raw_centers.windows(2).map(|w| w[1] - w[0]).collect();
    let crop_deltas: Vec<f32> = crop_centers.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        variance(&crop_deltas) < variance(&raw_deltas) * 0.25,
        "expected smoothed variance ({}) << raw variance ({})",
        variance(&crop_deltas),
        variance(&raw_deltas)
    );

    // Extreme out-of-frame detection on far right edge MUST clamp cleanly in-bounds.
    let edge_box = SubjectBoundingBox {
        x: 2_100.0,
        y: -50.0,
        width: 120.0,
        height: 180.0,
        confidence: 0.95,
    };
    let edge_crop = tracker.update(Some(&edge_box), dt, true).expect("edge crop");
    assert_eq!(edge_crop.x + edge_crop.width, 1_920);
    assert_eq!(edge_crop.y + edge_crop.height, 1_080);

    // Explicit shot boundary back to far-left speaker snaps immediately on a single frame.
    let left_cut = SubjectBoundingBox {
        x: 240.0,
        y: 300.0,
        width: 160.0,
        height: 200.0,
        confidence: 0.96,
    };
    let snapped = tracker.update(Some(&left_cut), dt, true).expect("shot snap");
    let snapped_cx = snapped.x as f32 + snapped.width as f32 * 0.5;
    assert!((snapped_cx - 320.0).abs() <= 2.0, "expected snap near 320, got {snapped_cx}");
}

#[test]
fn feather_portrait_alpha_matte_softens_edges_and_preserves_u8_bounds() {
    // 5x5 matte with a solid 3x3 foreground core (255) surrounded by background (0).
    let mut matte = vec![0u8; 25];
    for y in 1..4 {
        for x in 1..4 {
            matte[y * 5 + x] = 255;
        }
    }

    let feathered = feather_portrait_alpha_matte(&matte, 5, 5, 20, 235).expect("feather matte");
    assert_eq!(feathered.len(), 25);
    // Center pixel (2,2) stays solid foreground 255.
    assert_eq!(feathered[2 * 5 + 2], 255);
    // Corner pixel (0,0) has 1/9 foreground (28) -> softly feathered in (0, 255).
    assert!(feathered[0] > 0 && feathered[0] < 255);
    // Edge pixel (1,0) has 2/9 foreground (57) -> brighter than corner, dimmer than core.
    assert!(feathered[1] > feathered[0] && feathered[1] < 255);

    // Invalid dimensions or inverted thresholds fail cleanly.
    assert!(feather_portrait_alpha_matte(&matte, 4, 5, 20, 235).is_err());
    assert!(feather_portrait_alpha_matte(&matte, 5, 5, 200, 100).is_err());
}
