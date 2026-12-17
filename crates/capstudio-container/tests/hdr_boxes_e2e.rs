// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end tests for Milestone 16.4: ISO BMFF 10-bit HDR boxes (`colr`/`nclx`,
//! `mdcv`, `clli`) and 6-platform 10-bit HDR encoder profile negotiation.

use capstudio_container::hw_codec::VideoCodecKind;
use capstudio_container::hw_codec::encoder_router::{LICENSE_OS_NATIVE, LICENSE_SVT_AV1};
use capstudio_container::{
    CLLI_BOX_SIZE, COLR_NCLX_BOX_SIZE, COLOR_PRIMARIES_BT709, COLOR_PRIMARIES_BT2020, ColrNclxBox,
    ContainerError, ContentLightLevelInfoBox, Hdr10EncoderNegotiator, Hdr10NegotiationRequest,
    HdrCapabilityProbe, HdrEncoderBackend, HdrPixelFormat, HdrTargetPlatform, HdrTransferFunction,
    LICENSE_GPU_VIDEO_MIT, MATRIX_BT709, MATRIX_BT2020_NCL, MDCV_BOX_SIZE,
    MasteringDisplayColorVolumeBox, TRANSFER_BT709, TRANSFER_HLG_ARIB_B67, TRANSFER_PQ_ST2084,
};

fn default_pq_request() -> Hdr10NegotiationRequest {
    Hdr10NegotiationRequest {
        transfer: HdrTransferFunction::PqSt2084,
        full_range: false,
        mdcv: MasteringDisplayColorVolumeBox::bt2020_d65_1000_nits(),
        clli: ContentLightLevelInfoBox::new(1_000, 400).expect("valid clli"),
    }
}

fn empty_probe(platform: HdrTargetPlatform) -> HdrCapabilityProbe {
    HdrCapabilityProbe {
        platform,
        apple_vt_10bit: false,
        win_mf_10bit: false,
        android_mc_hdr10: false,
        linux_vulkan_video_10bit: false,
        linux_vaapi_10bit: false,
        webcodecs_10bit: false,
        svt_av1_10bit_available: false,
    }
}

#[test]
fn colr_nclx_pq_and_hlg_exact_big_endian_roundtrip() {
    let pq = ColrNclxBox::bt2020_pq(false);
    let pq_bytes = pq.to_bytes().expect("encode PQ colr");
    assert_eq!(pq_bytes.len(), COLR_NCLX_BOX_SIZE);
    assert_eq!(&pq_bytes[0..4], &19_u32.to_be_bytes());
    assert_eq!(&pq_bytes[4..8], b"colr");
    assert_eq!(&pq_bytes[8..12], b"nclx");
    assert_eq!(&pq_bytes[12..14], &9_u16.to_be_bytes());
    assert_eq!(&pq_bytes[14..16], &16_u16.to_be_bytes());
    assert_eq!(&pq_bytes[16..18], &9_u16.to_be_bytes());
    assert_eq!(pq_bytes[18], 0x00);
    assert_eq!(ColrNclxBox::from_bytes(&pq_bytes).expect("decode PQ colr"), pq);

    let hlg_full = ColrNclxBox::bt2020_hlg(true);
    let hlg_bytes = hlg_full.to_bytes().expect("encode HLG colr");
    assert_eq!(hlg_bytes.len(), COLR_NCLX_BOX_SIZE);
    assert_eq!(&hlg_bytes[14..16], &18_u16.to_be_bytes());
    assert_eq!(hlg_bytes[18], 0x80);
    assert_eq!(
        ColrNclxBox::from_bytes(&hlg_bytes).expect("decode HLG colr"),
        hlg_full
    );
}

#[test]
fn mdcv_bt2020_1000_and_4000_nit_presets_exact_big_endian_roundtrip() {
    let mdcv_1000 = MasteringDisplayColorVolumeBox::bt2020_d65_1000_nits();
    let bytes_1000 = mdcv_1000.to_bytes().expect("encode 1000-nit mdcv");
    assert_eq!(bytes_1000.len(), MDCV_BOX_SIZE);
    assert_eq!(&bytes_1000[0..4], &32_u32.to_be_bytes());
    assert_eq!(&bytes_1000[4..8], b"mdcv");
    // BT.2020 G=(8500, 39850), B=(6550, 2300), R=(35400, 14600), D65=(15635, 16450)
    assert_eq!(&bytes_1000[8..10], &8_500_u16.to_be_bytes());
    assert_eq!(&bytes_1000[10..12], &39_850_u16.to_be_bytes());
    assert_eq!(&bytes_1000[12..14], &6_550_u16.to_be_bytes());
    assert_eq!(&bytes_1000[14..16], &2_300_u16.to_be_bytes());
    assert_eq!(&bytes_1000[16..18], &35_400_u16.to_be_bytes());
    assert_eq!(&bytes_1000[18..20], &14_600_u16.to_be_bytes());
    assert_eq!(&bytes_1000[20..22], &15_635_u16.to_be_bytes());
    assert_eq!(&bytes_1000[22..24], &16_450_u16.to_be_bytes());
    assert_eq!(&bytes_1000[24..28], &10_000_000_u32.to_be_bytes());
    assert_eq!(&bytes_1000[28..32], &50_u32.to_be_bytes());
    assert_eq!(
        MasteringDisplayColorVolumeBox::from_bytes(&bytes_1000).expect("decode 1000-nit mdcv"),
        mdcv_1000
    );

    let mdcv_4000 = MasteringDisplayColorVolumeBox::bt2020_d65_4000_nits();
    let bytes_4000 = mdcv_4000.to_bytes().expect("encode 4000-nit mdcv");
    assert_eq!(bytes_4000.len(), MDCV_BOX_SIZE);
    assert_eq!(&bytes_4000[24..28], &40_000_000_u32.to_be_bytes());
    assert_eq!(
        MasteringDisplayColorVolumeBox::from_bytes(&bytes_4000).expect("decode 4000-nit mdcv"),
        mdcv_4000
    );
}

#[test]
fn clli_exact_big_endian_roundtrip() {
    let clli = ContentLightLevelInfoBox::new(1_000, 400).expect("valid clli");
    let bytes = clli.to_bytes().expect("encode clli");
    assert_eq!(bytes.len(), CLLI_BOX_SIZE);
    assert_eq!(&bytes[0..4], &12_u32.to_be_bytes());
    assert_eq!(&bytes[4..8], b"clli");
    assert_eq!(&bytes[8..10], &1_000_u16.to_be_bytes());
    assert_eq!(&bytes[10..12], &400_u16.to_be_bytes());
    assert_eq!(
        ContentLightLevelInfoBox::from_bytes(&bytes).expect("decode clli"),
        clli
    );

    // Equal MaxFALL == MaxCLL is permitted by CTA-861.3 invariant max_fall <= max_cll.
    let equal = ContentLightLevelInfoBox::new(600, 600).expect("equal clli");
    assert_eq!(
        ContentLightLevelInfoBox::from_bytes(&equal.to_bytes().expect("encode")).expect("decode"),
        equal
    );
}

#[test]
fn negotiator_selects_all_six_platforms_and_fallbacks() {
    let negotiator = Hdr10EncoderNegotiator;
    let req = default_pq_request();

    // 1. macOS & iOS -> Apple VideoToolbox HEVC Main10 / P010
    for apple_platform in [HdrTargetPlatform::MacOs, HdrTargetPlatform::Ios] {
        let mut probe = empty_probe(apple_platform);
        probe.apple_vt_10bit = true;
        let profile = negotiator.negotiate(&req, &probe).expect("apple vt hdr10");
        assert_eq!(profile.backend, HdrEncoderBackend::AppleVideoToolbox);
        assert_eq!(profile.codec, VideoCodecKind::Hevc);
        assert_eq!(profile.profile_name, "HEVC Main10");
        assert_eq!(profile.pixel_format, HdrPixelFormat::P010);
        assert_eq!(profile.bit_depth, 10);
        assert!(profile.zero_copy_gpu);
        assert!(!profile.sdr_agx_fallback);
        assert_eq!(profile.colr_box.color_primaries, COLOR_PRIMARIES_BT2020);
        assert_eq!(profile.colr_box.transfer_characteristics, TRANSFER_PQ_ST2084);
        assert_eq!(profile.colr_box.matrix_coefficients, MATRIX_BT2020_NCL);
    }

    // 2. Windows -> Media Foundation HEVC Main10 / P010
    let mut win_probe = empty_probe(HdrTargetPlatform::Windows);
    win_probe.win_mf_10bit = true;
    let win = negotiator.negotiate(&req, &win_probe).expect("win mf hdr10");
    assert_eq!(win.backend, HdrEncoderBackend::WindowsMediaFoundation);
    assert_eq!(win.profile_name, "HEVC Main10");
    assert_eq!(win.pixel_format, HdrPixelFormat::P010);
    assert_eq!(win.spdx_license, LICENSE_OS_NATIVE);

    // 3. Android -> AMediaCodec HEVCProfileMain10HDR10
    let mut android_probe = empty_probe(HdrTargetPlatform::Android);
    android_probe.android_mc_hdr10 = true;
    let android = negotiator.negotiate(&req, &android_probe).expect("android hdr10");
    assert_eq!(android.backend, HdrEncoderBackend::AndroidMediaCodec);
    assert_eq!(android.profile_name, "HEVCProfileMain10HDR10");
    assert_eq!(android.pixel_format, HdrPixelFormat::P010);

    // 4a. Linux with both Vulkan Video and VA-API -> prefers Vulkan Video (gpu-video MIT)
    let mut linux_vk = empty_probe(HdrTargetPlatform::Linux);
    linux_vk.linux_vulkan_video_10bit = true;
    linux_vk.linux_vaapi_10bit = true;
    linux_vk.svt_av1_10bit_available = true;
    let vk = negotiator.negotiate(&req, &linux_vk).expect("linux vulkan video");
    assert_eq!(vk.backend, HdrEncoderBackend::LinuxVulkanVideo);
    assert_eq!(vk.spdx_license, LICENSE_GPU_VIDEO_MIT);
    assert!(vk.zero_copy_gpu);

    // 4b. Linux without Vulkan Video -> falls back to VA-API 10-bit
    let mut linux_va = empty_probe(HdrTargetPlatform::Linux);
    linux_va.linux_vaapi_10bit = true;
    linux_va.svt_av1_10bit_available = true;
    let va = negotiator.negotiate(&req, &linux_va).expect("linux vaapi");
    assert_eq!(va.backend, HdrEncoderBackend::LinuxVaApi);
    assert_eq!(va.spdx_license, LICENSE_OS_NATIVE);

    // 4c. Linux without HW -> falls back to Tier-2 10-bit shiguredo_svt_av1
    let mut linux_sw = empty_probe(HdrTargetPlatform::Linux);
    linux_sw.svt_av1_10bit_available = true;
    let sw = negotiator.negotiate(&req, &linux_sw).expect("svt-av1 10-bit");
    assert_eq!(sw.backend, HdrEncoderBackend::SvtAv110Bit);
    assert_eq!(sw.codec, VideoCodecKind::Av1);
    assert_eq!(sw.pixel_format, HdrPixelFormat::Yuv420p10Le);
    assert_eq!(sw.bit_depth, 10);
    assert!(!sw.zero_copy_gpu);
    assert_eq!(sw.spdx_license, LICENSE_SVT_AV1);

    // 5a. WebCodecs with 10-bit support -> 10-bit HDR AV1
    let mut web_hdr_probe = empty_probe(HdrTargetPlatform::Web);
    web_hdr_probe.webcodecs_10bit = true;
    let hlg_req = Hdr10NegotiationRequest {
        transfer: HdrTransferFunction::HlgAribB67,
        ..req
    };
    let web_hdr = negotiator
        .negotiate(&hlg_req, &web_hdr_probe)
        .expect("webcodecs 10-bit");
    assert_eq!(web_hdr.backend, HdrEncoderBackend::WebCodecs);
    assert_eq!(web_hdr.bit_depth, 10);
    assert!(!web_hdr.sdr_agx_fallback);
    assert_eq!(web_hdr.colr_box.transfer_characteristics, TRANSFER_HLG_ARIB_B67);
    assert!(web_hdr.mdcv_box.is_some());
    assert!(web_hdr.clli_box.is_some());

    // 5b. WebCodecs without 10-bit support -> graceful AgX SDR BT.709 fallback
    let web_sdr_probe = empty_probe(HdrTargetPlatform::Web);
    let web_sdr = negotiator
        .negotiate(&req, &web_sdr_probe)
        .expect("webcodecs agx sdr fallback");
    assert_eq!(web_sdr.backend, HdrEncoderBackend::WebCodecs);
    assert_eq!(web_sdr.bit_depth, 8);
    assert_eq!(web_sdr.pixel_format, HdrPixelFormat::Nv12Sdr8Bit);
    assert!(web_sdr.sdr_agx_fallback);
    assert_eq!(web_sdr.colr_box.color_primaries, COLOR_PRIMARIES_BT709);
    assert_eq!(web_sdr.colr_box.transfer_characteristics, TRANSFER_BT709);
    assert_eq!(web_sdr.colr_box.matrix_coefficients, MATRIX_BT709);
    assert!(web_sdr.mdcv_box.is_none());
    assert!(web_sdr.clli_box.is_none());
}

#[test]
fn negative_fail_closed_box_and_invariant_validation() {
    // Truncated boxes
    assert!(matches!(
        ColrNclxBox::from_bytes(&[0, 0, 0, 19, b'c', b'o', b'l', b'r']),
        Err(ContainerError::Mp4Codec(_))
    ));
    assert!(matches!(
        MasteringDisplayColorVolumeBox::from_bytes(&[0; 16]),
        Err(ContainerError::Mp4Codec(_))
    ));
    assert!(matches!(
        ContentLightLevelInfoBox::from_bytes(&[0; 8]),
        Err(ContainerError::Mp4Codec(_))
    ));

    // Wrong 4CC header
    let mut bad_colr = ColrNclxBox::bt2020_pq(false).to_bytes().expect("colr");
    bad_colr[4..8].copy_from_slice(b"junk");
    assert!(matches!(
        ColrNclxBox::from_bytes(&bad_colr),
        Err(ContainerError::Mp4Codec(_))
    ));

    let mut bad_nclx = ColrNclxBox::bt2020_pq(false).to_bytes().expect("colr");
    bad_nclx[8..12].copy_from_slice(b"rICC");
    assert!(matches!(
        ColrNclxBox::from_bytes(&bad_nclx),
        Err(ContainerError::Mp4Codec(_))
    ));

    let mut bad_mdcv = MasteringDisplayColorVolumeBox::bt2020_d65_1000_nits()
        .to_bytes()
        .expect("mdcv");
    bad_mdcv[4..8].copy_from_slice(b"xxxx");
    assert!(matches!(
        MasteringDisplayColorVolumeBox::from_bytes(&bad_mdcv),
        Err(ContainerError::Mp4Codec(_))
    ));

    let mut bad_clli = ContentLightLevelInfoBox::new(1_000, 400)
        .expect("clli")
        .to_bytes()
        .expect("encode");
    bad_clli[4..8].copy_from_slice(b"yyyy");
    assert!(matches!(
        ContentLightLevelInfoBox::from_bytes(&bad_clli),
        Err(ContainerError::Mp4Codec(_))
    ));

    // Invalid transfer code
    let bad_transfer = ColrNclxBox {
        color_primaries: COLOR_PRIMARIES_BT2020,
        transfer_characteristics: 99,
        matrix_coefficients: MATRIX_BT2020_NCL,
        full_range_flag: false,
    };
    assert!(matches!(
        bad_transfer.to_bytes(),
        Err(ContainerError::InvalidArgument(_))
    ));

    // max_fall > max_cll
    assert!(matches!(
        ContentLightLevelInfoBox::new(400, 1_000),
        Err(ContainerError::InvalidArgument(_))
    ));

    // Zero luminance in clli and mdcv
    assert!(matches!(
        ContentLightLevelInfoBox::new(0, 0),
        Err(ContainerError::InvalidArgument(_))
    ));
    let mut zero_mdcv = MasteringDisplayColorVolumeBox::bt2020_d65_1000_nits();
    zero_mdcv.max_display_mastering_luminance = 0;
    assert!(matches!(
        zero_mdcv.to_bytes(),
        Err(ContainerError::InvalidArgument(_))
    ));

    // min_lum >= max_lum
    let mut inverted_mdcv = MasteringDisplayColorVolumeBox::bt2020_d65_1000_nits();
    inverted_mdcv.min_display_mastering_luminance = inverted_mdcv.max_display_mastering_luminance;
    assert!(matches!(
        inverted_mdcv.to_bytes(),
        Err(ContainerError::InvalidArgument(_))
    ));

    // No encoder available on non-Web platform fails closed
    let negotiator = Hdr10EncoderNegotiator;
    assert!(matches!(
        negotiator.negotiate(&default_pq_request(), &empty_probe(HdrTargetPlatform::Linux)),
        Err(ContainerError::InvalidArgument(_))
    ));
}
