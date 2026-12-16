// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative invariant tests for the M12.3 Zero-GPL
//! 3-Tier Video Encoder Router.

use capstudio_api::RationalTime;
use capstudio_container::hw_codec::encoder_router::{
    EncoderProbeSnapshot, EncoderProviderId, EncoderTier, LICENSE_OPENH264_LIBLOADING,
    LICENSE_RAV1E, LICENSE_SVT_AV1, OpenH264OptInPolicy, VideoEncoderRouter,
};
use capstudio_container::hw_codec::{
    CpuPixelFormat, DecodedVideoFrame, HardwareBackendKind, HardwareCodecCapabilities,
    SurfaceHandleMeta, VideoCodecKind, VideoEncoderConfig,
};

fn sample_config(codec: VideoCodecKind) -> VideoEncoderConfig {
    VideoEncoderConfig {
        codec,
        width: 1920,
        height: 1080,
        fps_num: 30,
        fps_den: 1,
        bitrate_bps: 8_000_000,
        keyframe_interval: 30,
    }
}

fn hw_cap(
    backend: HardwareBackendKind,
    available: bool,
    codecs: Vec<VideoCodecKind>,
) -> HardwareCodecCapabilities {
    HardwareCodecCapabilities {
        backend,
        supported_decode_codecs: codecs.clone(),
        supported_encode_codecs: codecs,
        zero_copy_gpu_handoff: true,
        max_width: 4096,
        max_height: 2160,
        hardware_available: available,
    }
}

fn test_frame(width: u32, height: u32, index: i64) -> DecodedVideoFrame {
    let pixel_count = (width as usize) * (height as usize);
    DecodedVideoFrame {
        width,
        height,
        pts: RationalTime::new(index, 30).expect("valid pts"),
        surface: SurfaceHandleMeta::CpuStaging {
            width,
            height,
            pixel_format: CpuPixelFormat::Rgba8,
        },
        rgba8: Some(vec![0x42; pixel_count * 4]),
        yuv420p: None,
    }
}

#[test]
fn tier1_routes_across_all_five_hardware_backends_and_respects_vaapi_probe() {
    let router = VideoEncoderRouter::new(OpenH264OptInPolicy::default()).expect("default policy");
    let cases = [
        (
            HardwareBackendKind::AppleVideoToolbox,
            EncoderProviderId::AppleVideoToolbox,
            false,
        ),
        (
            HardwareBackendKind::AndroidMediaCodec,
            EncoderProviderId::AndroidMediaCodec,
            false,
        ),
        (
            HardwareBackendKind::WindowsMediaFoundation,
            EncoderProviderId::WindowsMediaFoundation,
            false,
        ),
        (
            HardwareBackendKind::LinuxVaApi,
            EncoderProviderId::LinuxVaApi,
            true,
        ),
        (
            HardwareBackendKind::WebCodecs,
            EncoderProviderId::WebCodecs,
            false,
        ),
    ];

    for (backend, expected_provider, vaapi_verified) in cases {
        let snapshot = EncoderProbeSnapshot {
            hardware_backends: vec![hw_cap(backend, true, vec![VideoCodecKind::H264])],
            vaapi_runtime_verified: vaapi_verified,
            svt_av1_available: true,
            rav1e_available: true,
            allow_codec_fallback_to_av1: true,
        };
        let decision = router
            .route(&sample_config(VideoCodecKind::H264), &snapshot)
            .expect("should select Tier 1");
        assert_eq!(decision.tier, EncoderTier::Tier1Hardware);
        assert_eq!(decision.provider, expected_provider);
        assert_eq!(decision.effective_codec, VideoCodecKind::H264);
        assert!(decision.zero_copy_gpu);
    }

    // Negative: Linux VA-API marked available without runtime render-node verification must skip Tier 1.
    let unverified_vaapi = EncoderProbeSnapshot {
        hardware_backends: vec![hw_cap(
            HardwareBackendKind::LinuxVaApi,
            true,
            vec![VideoCodecKind::Av1],
        )],
        vaapi_runtime_verified: false,
        svt_av1_available: true,
        rav1e_available: true,
        allow_codec_fallback_to_av1: true,
    };
    let decision = router
        .route(&sample_config(VideoCodecKind::Av1), &unverified_vaapi)
        .expect("should fall back to Tier 2 SVT-AV1");
    assert_eq!(decision.tier, EncoderTier::Tier2SoftwareAv1);
    assert_eq!(decision.provider, EncoderProviderId::SvtAv1);
}

#[test]
fn tier2_falls_back_from_svt_av1_to_rav1e_and_encodes_real_av1_packet() {
    let router = VideoEncoderRouter::new(OpenH264OptInPolicy::default()).expect("default policy");
    let snapshot_svt = EncoderProbeSnapshot {
        hardware_backends: vec![],
        vaapi_runtime_verified: false,
        svt_av1_available: true,
        rav1e_available: true,
        allow_codec_fallback_to_av1: true,
    };

    let mut cfg = sample_config(VideoCodecKind::H264);
    cfg.width = 64;
    cfg.height = 64;

    let (decision_svt, mut enc_svt) = router
        .open_encoder(cfg.clone(), &snapshot_svt)
        .expect("SVT-AV1 route");
    assert_eq!(decision_svt.tier, EncoderTier::Tier2SoftwareAv1);
    assert_eq!(decision_svt.provider, EncoderProviderId::SvtAv1);
    assert_eq!(decision_svt.effective_codec, VideoCodecKind::Av1);
    assert_eq!(decision_svt.spdx_license, LICENSE_SVT_AV1);

    let packets = enc_svt
        .encode_frame(&test_frame(64, 64, 0))
        .expect("encode AV1 frame");
    assert_eq!(packets.len(), 1);
    assert_eq!(packets[0].codec, VideoCodecKind::Av1);
    assert!(packets[0].keyframe);
    assert!(!packets[0].payload.is_empty());

    // When SVT-AV1 is unavailable, router must deterministically select rav1e.
    let snapshot_rav1e = EncoderProbeSnapshot {
        svt_av1_available: false,
        ..snapshot_svt
    };
    let decision_rav1e = router
        .route(&cfg, &snapshot_rav1e)
        .expect("rav1e route");
    assert_eq!(decision_rav1e.tier, EncoderTier::Tier2SoftwareAv1);
    assert_eq!(decision_rav1e.provider, EncoderProviderId::Rav1e);
    assert_eq!(decision_rav1e.spdx_license, LICENSE_RAV1E);
}

#[test]
fn tier3_cisco_openh264_requires_explicit_opt_in_and_libloading_invariants() {
    let valid_sha = "a".repeat(64);
    let policy = OpenH264OptInPolicy {
        user_opted_in: true,
        libloading_only: true,
        library_path: Some("codecs/libopenh264.so.7".to_string()),
        expected_sha256: Some(valid_sha),
    };
    let router = VideoEncoderRouter::new(policy).expect("valid opt-in policy");
    let snapshot = EncoderProbeSnapshot {
        hardware_backends: vec![],
        vaapi_runtime_verified: false,
        svt_av1_available: true,
        rav1e_available: true,
        allow_codec_fallback_to_av1: true,
    };

    let mut cfg = sample_config(VideoCodecKind::H264);
    cfg.width = 64;
    cfg.height = 64;

    let (decision, mut encoder) = router
        .open_encoder(cfg, &snapshot)
        .expect("Tier 3 opt-in route");
    assert_eq!(decision.tier, EncoderTier::Tier3OptInCiscoOpenH264);
    assert_eq!(decision.provider, EncoderProviderId::CiscoOpenH264Libloading);
    assert_eq!(decision.effective_codec, VideoCodecKind::H264);
    assert_eq!(decision.spdx_license, LICENSE_OPENH264_LIBLOADING);

    let packets = encoder
        .encode_frame(&test_frame(64, 64, 0))
        .expect("encode H264 frame");
    assert_eq!(packets.len(), 1);
    assert_eq!(packets[0].codec, VideoCodecKind::H264);
}

#[test]
fn rejects_openh264_source_flag_traversal_bad_sha_and_unavailable_routes() {
    // 1. Ban openh264/source static mode unconditionally.
    let static_source_policy = OpenH264OptInPolicy {
        user_opted_in: false,
        libloading_only: false,
        library_path: None,
        expected_sha256: None,
    };
    assert!(VideoEncoderRouter::new(static_source_policy).is_err());

    // 2. Reject path traversal in dynamic library path.
    let traversal_policy = OpenH264OptInPolicy {
        user_opted_in: true,
        libloading_only: true,
        library_path: Some("../evil/libopenh264.so".to_string()),
        expected_sha256: Some("b".repeat(64)),
    };
    assert!(VideoEncoderRouter::new(traversal_policy).is_err());

    // 3. Reject non-shared-library path and malformed SHA-256.
    let bad_ext_policy = OpenH264OptInPolicy {
        user_opted_in: true,
        libloading_only: true,
        library_path: Some("codecs/openh264.txt".to_string()),
        expected_sha256: Some("b".repeat(64)),
    };
    assert!(VideoEncoderRouter::new(bad_ext_policy).is_err());

    let bad_sha_policy = OpenH264OptInPolicy {
        user_opted_in: true,
        libloading_only: true,
        library_path: Some("codecs/libopenh264.dylib".to_string()),
        expected_sha256: Some("not-a-sha256".to_string()),
    };
    assert!(VideoEncoderRouter::new(bad_sha_policy).is_err());

    // 4. Fail closed when Tier-1 HW is absent, AV1 fallback disabled, and OpenH264 opt-in disabled.
    let router = VideoEncoderRouter::new(OpenH264OptInPolicy::default()).expect("default policy");
    let empty_snapshot = EncoderProbeSnapshot {
        hardware_backends: vec![],
        vaapi_runtime_verified: false,
        svt_av1_available: true,
        rav1e_available: true,
        allow_codec_fallback_to_av1: false,
    };
    assert!(
        router
            .route(&sample_config(VideoCodecKind::H264), &empty_snapshot)
            .is_err()
    );
}
