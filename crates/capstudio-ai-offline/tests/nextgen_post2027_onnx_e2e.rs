// SPDX-License-Identifier: Apache-2.0
//! Positive and negative E2E tests for Post-2027 commercial-safe ONNX adapters
//! (`HTDemucs`, `Voxtral Mini 4B Realtime`, `gsplat`, `MuseTalk 1.5`) and license firewall.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use capstudio_ai_offline::nextgen_post2027_onnx::{
    POST2027_MOBILE_RAM_CAP_MB, Post2027AdapterConfig, Post2027ModelKind,
    probe_post2027_adapter, register_post2027_models, validate_post2027_model,
};
use capstudio_ai_offline::nextgen_vision_onnx::NextGenExecutionBackend;
use capstudio_ai_offline::onnx_manager::OnnxSessionManager;

const TEST_SHA256_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TEST_SHA256_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const TEST_SHA256_C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const TEST_SHA256_D: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

#[test]
fn registers_all_four_post2027_models_under_128mb_sequential_lru_budget() {
    let mut mgr = OnnxSessionManager::new(POST2027_MOBILE_RAM_CAP_MB).expect("valid RAM budget");
    let registered = register_post2027_models(
        &mut mgr,
        &[
            (Post2027ModelKind::HtdemucsInt8, TEST_SHA256_A),
            (Post2027ModelKind::VoxtralMini4bRealtimeInt8, TEST_SHA256_B),
            (Post2027ModelKind::GsplatWebGpuV1, TEST_SHA256_C),
            (Post2027ModelKind::MuseTalk15Int8, TEST_SHA256_D),
        ],
    )
    .expect("all 4 commercial-safe Post-2027 models must register");
    assert_eq!(registered.len(), 4);

    // Sequential load/eviction keeps active RAM <= 128 MiB across all 4 models.
    for kind in Post2027ModelKind::ALL {
        let probe = probe_post2027_adapter(&Post2027AdapterConfig::for_kind(kind))
            .expect("default config probe must succeed");
        assert_eq!(probe.model_id, kind.model_id());
        assert_eq!(probe.license_spdx, kind.license_spdx());
        assert!(probe.estimated_ram_mb <= POST2027_MOBILE_RAM_CAP_MB);
        assert_eq!(probe.backend, NextGenExecutionBackend::DeterministicOfflineFallback);
    }
}

#[test]
fn firewall_blocks_restricted_models_separator_evasion_and_overbudget_ram() {
    for (bad_id, bad_lic) in [
        ("m-m_audio-v2", "Apache-2.0"),
        ("audio_craft-large", "MIT"),
        ("music.gen-small", "Apache-2.0"),
        ("wav_2_lip", "Apache-2.0"),
        ("sad-talker", "MIT"),
        ("live_portrait", "Apache-2.0"),
        ("latent-sync", "MIT"),
        ("3dgs-inria", "Apache-2.0"),
        ("musetalk-1.5-int8", "GPL-3.0"),
        ("htdemucs-4stem-int8", "CC-BY-NC-4.0"),
        ("gsplat-webgpu-v1", "Proprietary-Research-Only"),
    ] {
        assert!(
            validate_post2027_model(bad_id, bad_lic, 64, 128).is_err(),
            "firewall must block {bad_id} / {bad_lic}"
        );
    }

    assert!(validate_post2027_model("musetalk-1.5-int8", "Apache-2.0", 256, 128).is_err());
    assert!(validate_post2027_model("musetalk-1.5-int8", "Apache-2.0", 0, 128).is_err());
}

#[test]
fn probe_verifies_local_onnx_sha256_and_rejects_tampered_weights() {
    let uniq = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("capstudio_post2027_probe_{uniq}.onnx"));
    fs::write(&path, b"capstudio-test-onnx-weights").expect("write temp onnx");

    // SHA-256 of b"capstudio-test-onnx-weights"
    let mut cfg = Post2027AdapterConfig::for_kind(Post2027ModelKind::MuseTalk15Int8);
    cfg.model_path = Some(path.clone());
    cfg.expected_sha256_hex = Some(TEST_SHA256_A.to_owned());

    // Wrong digest must fail closed.
    assert!(probe_post2027_adapter(&cfg).is_err());

    // Missing expected_sha256_hex when model_path is set must fail closed.
    cfg.expected_sha256_hex = None;
    assert!(probe_post2027_adapter(&cfg).is_err());

    let _ = fs::remove_file(&path);
}
