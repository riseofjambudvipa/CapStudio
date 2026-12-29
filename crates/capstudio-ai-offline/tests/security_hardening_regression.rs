// SPDX-License-Identifier: Apache-2.0
//! Security regression tests for offline AI license firewalls, ONNX registry, and streaming SHA-256.

use std::path::PathBuf;

use capstudio_ai_offline::{
    ExecutionProvider, NextGenVisionAdapterConfig, NextGenVisionModelKind, OfflineAiError,
    OfflineTaskKind, OnnxModelDescriptor, QuantizationKind, OnnxSessionManager, Siglip2OnnxAdapter,
    validate_asr_license_and_model_id, validate_commercial_multimodal_model,
    validate_commercial_vision_model_id, validate_denoise_matting_model_id,
};

#[test]
fn license_firewalls_block_separator_and_whitespace_evasion() {
    for bad in [
        "depth_anything_v2_base",
        "depth anything v2 base",
        "video_depth_anything_large",
        "mobile_clip",
        "edge_sam",
        "mm_audio",
    ] {
        assert!(
            matches!(
                validate_commercial_multimodal_model(bad, "Apache-2.0"),
                Err(OfflineAiError::DisallowedLicense { .. })
            ),
            "multimodal firewall must block {bad}"
        );
    }

    for bad in ["depth anything v2 base", "depthanythingv2base", "bria_rmbg", "rmbg_2.0", "big_lama"]
    {
        assert!(
            matches!(
                validate_commercial_vision_model_id(bad),
                Err(OfflineAiError::DisallowedLicense { .. })
            ),
            "commercial vision firewall must block {bad}"
        );
    }

    for bad in ["bria_rmbg_2.0", "rmbg_2.0", "rembg_default", "robust video matting"] {
        assert!(
            matches!(
                validate_denoise_matting_model_id(bad),
                Err(OfflineAiError::DisallowedLicense { .. })
            ),
            "denoise/matting firewall must block {bad}"
        );
    }

    for bad in ["moonshine community", "moonshine_v1", "sense voice", "fun asr", "nllb 200"] {
        assert!(
            matches!(
                validate_asr_license_and_model_id(bad, "Apache-2.0"),
                Err(OfflineAiError::DisallowedLicense { .. })
            ),
            "ASR firewall must block {bad}"
        );
    }

    // Positive control: canonical Apache-2.0 models remain allowed.
    assert!(validate_commercial_multimodal_model("siglip2-base-patch16-int8", "Apache-2.0").is_ok());
    assert!(validate_commercial_multimodal_model("sam2.1-hiera-tiny-int8", "Apache-2.0").is_ok());
}

#[test]
fn onnx_manager_blocks_forged_spdx_for_banned_model_and_evicts_stale_session() {
    let mut mgr = OnnxSessionManager::new(128).expect("valid RAM cap");
    let forged = OnnxModelDescriptor {
        model_id: "mobile_clip".to_string(),
        task: OfflineTaskKind::VisionLanguageEmbedding,
        license_spdx: "Apache-2.0".to_string(),
        sha256_hex: "a".repeat(64),
        quantization: QuantizationKind::Int8,
        estimated_ram_mb: 32,
        preferred_providers: vec![ExecutionProvider::Cpu],
    };
    assert!(matches!(
        mgr.register_model(forged),
        Err(OfflineAiError::DisallowedLicense { .. })
    ));

    let valid = OnnxModelDescriptor {
        model_id: "siglip2-base-patch16-int8".to_string(),
        task: OfflineTaskKind::VisionLanguageEmbedding,
        license_spdx: "Apache-2.0".to_string(),
        sha256_hex: "b".repeat(64),
        quantization: QuantizationKind::Int8,
        estimated_ram_mb: 64,
        preferred_providers: vec![ExecutionProvider::Cpu],
    };
    mgr.register_model(valid.clone()).expect("register valid");
    let s1 = mgr
        .acquire_session("siglip2-base-patch16-int8", &[ExecutionProvider::Cpu])
        .expect("acquire initial");
    assert_eq!(s1.reserved_ram_mb, 64);

    // Re-register with larger RAM exceeding manager cap: stale active session must be evicted.
    let updated = OnnxModelDescriptor {
        estimated_ram_mb: 256,
        ..valid
    };
    mgr.register_model(updated).expect("re-register");
    assert_eq!(mgr.active_session_count(), 0);
    assert!(matches!(
        mgr.acquire_session("siglip2-base-patch16-int8", &[ExecutionProvider::Cpu]),
        Err(OfflineAiError::MemoryBudgetExceeded { .. })
    ));
}

#[test]
fn vision_adapter_rejects_model_id_mismatch_and_invalid_sha256_format() {
    let mut wrong_id = NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::Sam21HieraTinyInt8);
    assert!(Siglip2OnnxAdapter::new(wrong_id.clone()).is_err());

    // Directory path must fail closed (!is_file()).
    wrong_id.model_id = NextGenVisionModelKind::Siglip2BaseInt8.model_id().to_string();
    wrong_id.model_path = Some(PathBuf::from("."));
    assert!(Siglip2OnnxAdapter::new(wrong_id.clone()).is_err());

    // Malformed SHA-256 hex length must fail closed on a real file.
    let tmp = std::env::temp_dir().join("capstudio_siglip2_sec_test.onnx");
    std::fs::write(&tmp, b"dummy-onnx-weights").expect("write temp file");
    let mut bad_hex = NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::Siglip2BaseInt8);
    bad_hex.model_path = Some(tmp.clone());
    bad_hex.expected_sha256_hex = Some("not-a-64-char-hex".to_string());
    assert!(Siglip2OnnxAdapter::new(bad_hex).is_err());

    // Valid matching SHA-256 passes streaming verification.
    let mut good = NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::Siglip2BaseInt8);
    good.model_path = Some(tmp.clone());
    good.expected_sha256_hex = Some(capstudio_ai_offline::sha256_hex(b"dummy-onnx-weights"));
    assert!(Siglip2OnnxAdapter::new(good).is_ok());
    let _ = std::fs::remove_file(&tmp);
}
