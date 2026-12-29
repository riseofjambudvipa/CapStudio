// SPDX-License-Identifier: Apache-2.0
//! End-to-end tests for the Apache-2.0 multimodal embedding, segmentation,
//! and depth model registry and its non-commercial license firewall.

use capstudio_ai_offline::{
    MultimodalDeviceTier, OfflineAiError, OfflineTaskKind, OnnxSessionManager,
    commercial_safe_multimodal_models, to_onnx_descriptor, validate_commercial_multimodal_model,
};

#[test]
fn commercial_safe_catalog_registers_cleanly_in_onnx_session_manager() {
    let models = commercial_safe_multimodal_models();
    assert!(models.len() >= 4);

    let mut mgr = OnnxSessionManager::new(512).expect("manager");
    let fake_sha = "a".repeat(64);
    for spec in &models {
        assert_eq!(spec.license_spdx, "Apache-2.0");
        if spec.tier == MultimodalDeviceTier::Mobile128Mb {
            assert!(
                spec.estimated_ram_mb <= 128,
                "mobile model {} exceeded 128 MiB cap",
                spec.model_id
            );
        }
        let desc = to_onnx_descriptor(spec, fake_sha.clone()).expect("valid descriptor");
        mgr.register_model(desc).expect("register model");
    }

    let siglip = models
        .iter()
        .find(|m| m.model_id == "siglip2-base-patch16-int8")
        .expect("siglip2 mobile entry");
    assert_eq!(siglip.task, OfflineTaskKind::VisionLanguageEmbedding);
    assert_eq!(siglip.embedding_dim, 768);
}

#[test]
fn license_firewall_blocks_non_commercial_and_copyleft_models() {
    let blocked = [
        ("mobileclip-s2-int8", "Apache-2.0"),
        ("edgesam-3x-int8", "Apache-2.0"),
        ("depth-anything-v2-base", "Apache-2.0"),
        ("depth-anything-v2-large", "Apache-2.0"),
        ("video-depth-anything-large", "Apache-2.0"),
        ("mmaudio-v2-large", "Apache-2.0"),
        ("custom-gpl-model", "GPL-3.0"),
        ("custom-nc-model", "CC-BY-NC-4.0"),
    ];
    for (id, spdx) in blocked {
        let err = validate_commercial_multimodal_model(id, spdx);
        assert!(
            matches!(err, Err(OfflineAiError::DisallowedLicense { .. })),
            "expected DisallowedLicense for {id} ({spdx}), got {err:?}"
        );
    }
}
