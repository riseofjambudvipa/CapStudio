// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_offline::{
    DenoiseMattingDescriptor, DenoiseMattingRegistry, DenoiseOnnxModel, DeviceTier,
    EnhanceMattingTask, OfflineAiError, PortraitMattingModel, sha256_hex, smooth_matte_ema,
};

#[test]
fn default_permissive_denoise_and_matting_registry_loads_and_activates_sequentially() {
    let mut reg = DenoiseMattingRegistry::with_default_permissive_models(DeviceTier::Mobile128Mb)
        .expect("register 5 verified permissive models");
    assert_eq!(reg.len(), 5);
    assert!(!reg.is_empty());

    let activated = reg
        .activate_sequential(
            "deepfilternet3-48k-onnx",
            b"capstudio-m13-deepfilternet3-48k-onnx-v1",
        )
        .expect("activate DeepFilterNet3");
    assert_eq!(activated.sample_rate_hz, Some(48_000));
    assert_eq!(reg.active_model_id(), Some("deepfilternet3-48k-onnx"));

    let activated_matte = reg
        .activate_sequential(
            "modnet-portrait-fp16-onnx",
            b"capstudio-m13-modnet-portrait-fp16-onnx-v1",
        )
        .expect("evict denoiser and activate MODNet sequentially");
    assert_eq!(activated_matte.task, EnhanceMattingTask::PortraitMatting);
    assert_eq!(reg.active_model_id(), Some("modnet-portrait-fp16-onnx"));

    assert_eq!(
        DenoiseMattingRegistry::select_denoiser_for_rate(16_000),
        DenoiseOnnxModel::GtcrnInt8
    );
    assert_eq!(
        DenoiseMattingRegistry::select_denoiser_for_rate(48_000),
        DenoiseOnnxModel::DeepFilterNet3
    );
    assert_eq!(
        DenoiseMattingRegistry::select_matting_for_mode(false, false),
        PortraitMattingModel::MediaPipeSelfie
    );
    assert_eq!(
        DenoiseMattingRegistry::select_matting_for_mode(true, false),
        PortraitMattingModel::ModNetFp16
    );
    assert_eq!(
        DenoiseMattingRegistry::select_matting_for_mode(false, true),
        PortraitMattingModel::U2Netp
    );
}

#[test]
fn hard_bans_rmbg_cc_by_nc_rvm_gpl_oversized_mobile_and_tampered_sha() {
    let mut reg = DenoiseMattingRegistry::new(DeviceTier::Mobile128Mb);

    for (id, license) in [
        ("bria-rmbg-2.0-onnx", "CC-BY-NC-4.0"),
        ("rmbg-3.0-fp16", "MIT"),
        ("RobustVideoMatting-mobilenetv3", "GPL-3.0"),
        ("rembg-default-u2net", "Apache-2.0"),
    ] {
        let err = reg
            .register(DenoiseMattingDescriptor {
                model_id: id.to_string(),
                task: EnhanceMattingTask::PortraitMatting,
                license_spdx: license.to_string(),
                weight_mib: 12.0,
                estimated_ram_mb: 48,
                sha256_hex: sha256_hex(id.as_bytes()),
                sample_rate_hz: None,
            })
            .expect_err("banned model must be rejected");
        assert!(matches!(err, OfflineAiError::DisallowedLicense { .. }));
    }

    // MossFormer2 94.3 MiB exceeds 50 MiB mobile denoiser cap.
    let oversized = reg
        .register(DenoiseMattingDescriptor {
            model_id: "mossformer2-se-48k-int8".to_string(),
            task: EnhanceMattingTask::SpeechDenoise,
            license_spdx: "MIT".to_string(),
            weight_mib: 94.3,
            estimated_ram_mb: 110,
            sha256_hex: sha256_hex(b"mossformer2"),
            sample_rate_hz: Some(48_000),
        })
        .expect_err("oversized mobile denoiser must be rejected");
    assert!(matches!(
        oversized,
        OfflineAiError::MemoryBudgetExceeded { .. }
    ));

    // Tampered payload rejected by SHA-256 verification.
    let mut default_reg =
        DenoiseMattingRegistry::with_default_permissive_models(DeviceTier::Mobile128Mb)
            .expect("defaults");
    let bad_sha = default_reg
        .activate_sequential("gtcrn-16k-int8-onnx", b"tampered-weights")
        .expect_err("tampered payload must fail SHA-256");
    assert!(matches!(bad_sha, OfflineAiError::IntegrityMismatch { .. }));
}

#[test]
fn temporal_ema_matte_smoothing_dampens_flicker_and_rejects_bad_inputs() {
    let prev = vec![0_u8, 100, 200, 255];
    let curr = vec![200_u8, 200, 100, 55];
    let smoothed = smooth_matte_ema(&prev, &curr, 0.25).expect("ema smooth");
    assert_eq!(smoothed, vec![50, 125, 175, 205]);

    assert!(smooth_matte_ema(&[], &[], 0.5).is_err());
    assert!(smooth_matte_ema(&[0, 1], &[0], 0.5).is_err());
    assert!(smooth_matte_ema(&[0], &[1], 1.5).is_err());
    assert!(smooth_matte_ema(&[0], &[1], f32::NAN).is_err());
}
