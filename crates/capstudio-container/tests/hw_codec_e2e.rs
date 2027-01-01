// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Module:     crates/capstudio-container/tests/hw_codec_e2e.rs
// Purpose:    End-to-end hardware and software video codec roundtrip tests.
// Platforms:  Windows, macOS, Linux, Android, iOS, Web
// Invariants: Preserves rational PTS and validates platform-native GPU surfaces or RGBA8 CPU fallback.
// License:    Apache-2.0 (Zero-GPL; see LICENSE and NOTICE)

//! End-to-end tests for the 6-Platform Zero-GPL Hardware Video Codec Layer
//! (`hw_codec`): Annex-B <-> AVCC roundtrip, HEVC `hvcC` & AV1 `av1C` validation,
//! negative malformed-bitstream / zero-dimension rejections, and encoder/decoder
//! factory + software-fallback roundtrip with exact `RationalTime` PTS/DTS preservation.

use capstudio_api::RationalTime;
use capstudio_container::ContainerError;
use capstudio_container::hw_codec::bitstream::{
    annex_b_to_avcc, avcc_to_annex_b, encode_leb128, has_av1_sequence_header, parse_av1c_config,
    parse_avcc_config, parse_hvcc_config, validate_av1_obu_stream, validate_avcc_packet,
    validate_hevc_length_prefixed_packet,
};
use capstudio_container::hw_codec::{
    CpuPixelFormat, DecodedVideoFrame, EncodedVideoPacket, HardwareBackendKind, SurfaceHandleMeta,
    VideoCodecKind, VideoDecoderConfig, VideoEncoderConfig, android_mc, apple_vt,
    create_video_decoder, create_video_decoder_for_backend, create_video_encoder,
    create_video_encoder_for_backend, linux_vaapi, probe_all_backends, select_best_backend,
    web_codecs, win_mf,
};

#[test]
fn annex_b_and_avcc_roundtrip_and_avcc_config_parsing() {
    let sps = [0x67_u8, 0x64, 0x00, 0x28, 0xAC, 0xD9, 0x40];
    let pps = [0x68_u8, 0xEB, 0xE3, 0xCB, 0x22, 0xC0];
    let idr = [0x65_u8, 0x88, 0x84, 0x21, 0xA0, 0x01, 0x02, 0x03];

    // Mix 4-byte and 3-byte Annex-B start codes.
    let mut annex_b = Vec::new();
    annex_b.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
    annex_b.extend_from_slice(&sps);
    annex_b.extend_from_slice(&[0x00, 0x00, 0x01]);
    annex_b.extend_from_slice(&pps);
    annex_b.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
    annex_b.extend_from_slice(&idr);

    let avcc4 = annex_b_to_avcc(&annex_b, 4).expect("annex-b to avcc (4-byte)");
    let nal_types = validate_avcc_packet(&avcc4, 4).expect("validate avcc4");
    assert_eq!(nal_types, vec![7, 8, 5]);

    let roundtrip_annex_b = avcc_to_annex_b(&avcc4, 4).expect("avcc to annex-b");
    let avcc4_again = annex_b_to_avcc(&roundtrip_annex_b, 4).expect("re-convert to avcc4");
    assert_eq!(avcc4, avcc4_again);

    // Also verify 2-byte length prefix roundtrip.
    let avcc2 = annex_b_to_avcc(&annex_b, 2).expect("annex-b to avcc (2-byte)");
    assert_eq!(
        avcc_to_annex_b(&avcc2, 2).expect("avcc2 to annex-b"),
        roundtrip_annex_b
    );

    // Build and parse a valid ISO 14496-15 avcC record.
    let mut avcc_record = vec![
        1,    // configurationVersion
        100,  // AVCProfileIndication (High)
        0x00, // profile_compatibility
        40,   // AVCLevelIndication (4.0)
        0xFF, // lengthSizeMinusOne = 3 (4 bytes)
        0xE1, // numOfSequenceParameterSets = 1
    ];
    avcc_record.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    avcc_record.extend_from_slice(&sps);
    avcc_record.push(1); // numOfPictureParameterSets = 1
    avcc_record.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    avcc_record.extend_from_slice(&pps);

    let summary = parse_avcc_config(&avcc_record).expect("parse avcC");
    assert_eq!(summary.profile_idc, 100);
    assert_eq!(summary.level_idc, 40);
    assert_eq!(summary.nal_length_size, 4);
    assert_eq!(summary.sps_units, vec![sps.to_vec()]);
    assert_eq!(summary.pps_units, vec![pps.to_vec()]);
}

#[test]
fn hevc_hvcc_and_nal_packet_validation() {
    let vps = [0x40_u8, 0x01, 0x0C, 0x01, 0xFF, 0xFF]; // type 32, tid+1 = 1
    let sps = [0x42_u8, 0x01, 0x01, 0x01, 0x60, 0x00]; // type 33, tid+1 = 1
    let pps = [0x44_u8, 0x01, 0xC1, 0x73]; // type 34, tid+1 = 1

    let mut hvcc = vec![0_u8; 23];
    hvcc[0] = 1; // configurationVersion
    hvcc[1] = 0x01; // Main profile (idc=1, tier=0, space=0)
    hvcc[12] = 120; // Level 4.0
    hvcc[21] = 0xFF; // lengthSizeMinusOne = 3 -> 4 bytes
    hvcc[22] = 3; // numOfArrays = 3 (VPS, SPS, PPS)

    for (nal_type, nal) in [(32_u8, vps.as_slice()), (33, sps.as_slice()), (34, pps.as_slice())] {
        hvcc.push(0x80 | nal_type);
        hvcc.extend_from_slice(&1_u16.to_be_bytes());
        hvcc.extend_from_slice(&(nal.len() as u16).to_be_bytes());
        hvcc.extend_from_slice(nal);
    }

    let summary = parse_hvcc_config(&hvcc).expect("parse hvcC");
    assert_eq!(summary.profile_idc, 1);
    assert_eq!(summary.level_idc, 120);
    assert_eq!(summary.nal_length_size, 4);
    assert_eq!(summary.vps_count, 1);
    assert_eq!(summary.sps_count, 1);
    assert_eq!(summary.pps_count, 1);
    assert_eq!(summary.total_nal_count, 3);

    // Validate length-prefixed HEVC access unit (IDR_W_RADL type 19).
    let idr = [0x26_u8, 0x01, 0xAF, 0x04, 0x90];
    let mut packet = Vec::new();
    packet.extend_from_slice(&(idr.len() as u32).to_be_bytes());
    packet.extend_from_slice(&idr);

    let headers = validate_hevc_length_prefixed_packet(&packet, 4).expect("validate hevc packet");
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].nal_unit_type, 19);
    assert_eq!(headers[0].nuh_temporal_id_plus1, 1);
}

#[test]
fn av1_av1c_and_obu_sequence_header_validation() {
    let seq_payload = [0x00_u8, 0x00, 0x00, 0x04, 0x68, 0x8F, 0xC0];
    let frame_payload = [0x10_u8, 0x20, 0x30, 0x40];

    let mut obu_stream = Vec::new();
    // OBU_SEQUENCE_HEADER (type 1) with obu_has_size_field = 1 -> 0x0A
    obu_stream.push(0x0A);
    encode_leb128(seq_payload.len(), &mut obu_stream);
    obu_stream.extend_from_slice(&seq_payload);
    // OBU_FRAME (type 6) with obu_has_size_field = 1 -> 0x32
    obu_stream.push(0x32);
    encode_leb128(frame_payload.len(), &mut obu_stream);
    obu_stream.extend_from_slice(&frame_payload);

    let obus = validate_av1_obu_stream(&obu_stream).expect("validate av1 obu stream");
    assert_eq!(obus.len(), 2);
    assert_eq!(obus[0].obu_type, 1);
    assert_eq!(obus[1].obu_type, 6);
    assert!(has_av1_sequence_header(&obu_stream).expect("seq header check"));

    // Build av1C config embedding the sequence header OBU.
    let mut av1c = vec![
        0x81, // marker=1, version=1
        0x08, // seq_profile=0, seq_level_idx_0=8
        0x0C, // 8-bit 4:2:0 (chroma_subsampling_x=1, chroma_subsampling_y=1)
        0x00, // reserved=0, initial_presentation_delay_present=0
    ];
    av1c.push(0x0A);
    encode_leb128(seq_payload.len(), &mut av1c);
    av1c.extend_from_slice(&seq_payload);

    let summary = parse_av1c_config(&av1c).expect("parse av1C");
    assert_eq!(summary.seq_profile, 0);
    assert_eq!(summary.seq_level_idx_0, 8);
    assert!(summary.chroma_subsampling_x);
    assert!(summary.chroma_subsampling_y);
    assert!(summary.has_sequence_header_obu);
}

#[test]
fn negative_malformed_nal_truncated_length_and_zero_dimensions_are_rejected() {
    // H.264: forbidden_zero_bit set (0x80 | 0x65 = 0xE5).
    assert!(matches!(
        annex_b_to_avcc(&[0x00, 0x00, 0x00, 0x01, 0xE5, 0x01], 4),
        Err(ContainerError::Mp4Codec(_))
    ));
    // H.264: missing leading start code.
    assert!(matches!(
        annex_b_to_avcc(&[0x67, 0x64, 0x00, 0x28], 4),
        Err(ContainerError::Mp4Codec(_))
    ));
    // H.264: empty NAL between back-to-back start codes.
    assert!(matches!(
        annex_b_to_avcc(&[0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x01, 0x65], 4),
        Err(ContainerError::Mp4Codec(_))
    ));
    // AVCC: truncated length prefix (only 2 bytes for 4-byte length size).
    assert!(matches!(
        avcc_to_annex_b(&[0x00, 0x00], 4),
        Err(ContainerError::Mp4Codec(_))
    ));
    // AVCC: length claims 100 bytes but only 2 bytes remain.
    assert!(matches!(
        avcc_to_annex_b(&[0x00, 0x00, 0x00, 0x64, 0x65, 0x88], 4),
        Err(ContainerError::Mp4Codec(_))
    ));
    // AVCC: zero-length NAL unit.
    assert!(matches!(
        avcc_to_annex_b(&[0x00, 0x00, 0x00, 0x00], 4),
        Err(ContainerError::Mp4Codec(_))
    ));

    // HEVC: nuh_temporal_id_plus1 == 0 is invalid.
    assert!(matches!(
        validate_hevc_length_prefixed_packet(&[0x00, 0x00, 0x00, 0x02, 0x26, 0x00], 4),
        Err(ContainerError::Mp4Codec(_))
    ));
    // HEVC: truncated hvcC record (<23 bytes).
    assert!(matches!(
        parse_hvcc_config(&[1; 10]),
        Err(ContainerError::Mp4Codec(_))
    ));

    // AV1: obu_forbidden_bit set.
    assert!(matches!(
        validate_av1_obu_stream(&[0x8A, 0x01, 0x00]),
        Err(ContainerError::Mp4Codec(_))
    ));
    // AV1: truncated OBU payload (declares 10 bytes, only 1 follows).
    assert!(matches!(
        validate_av1_obu_stream(&[0x0A, 0x0A, 0x00]),
        Err(ContainerError::Mp4Codec(_))
    ));
    // AV1: invalid av1C (twelve_bit=1 without high_bitdepth=1).
    assert!(matches!(
        parse_av1c_config(&[0x81, 0x08, 0x20, 0x00]),
        Err(ContainerError::Mp4Codec(_))
    ));

    // Zero and odd dimensions must fail decoder & encoder config validation.
    let zero_dec = VideoDecoderConfig {
        codec: VideoCodecKind::H264,
        width: 0,
        height: 720,
        extradata: Vec::new(),
    };
    assert!(matches!(
        create_video_decoder(zero_dec),
        Err(ContainerError::InvalidArgument(_))
    ));

    let odd_enc = VideoEncoderConfig {
        codec: VideoCodecKind::Av1,
        width: 1279,
        height: 720,
        fps_num: 30,
        fps_den: 1,
        bitrate_bps: 4_000_000,
        keyframe_interval: 30,
    };
    assert!(matches!(
        create_video_encoder(odd_enc),
        Err(ContainerError::InvalidArgument(_))
    ));
}

#[test]
fn factory_selects_backend_and_roundtrips_all_codecs_preserving_rational_time() {
    let all_caps = probe_all_backends();
    assert_eq!(all_caps.len(), 6);
    assert!(all_caps.iter().any(|c| c.backend == HardwareBackendKind::SoftwareFallback && c.hardware_available));

    // Verify all 5 platform surface metadata builders construct valid zero-copy descriptors.
    let pts_sample = RationalTime::from_frames(3, 30_000, 1_001).expect("ntsc pts");
    assert!(matches!(
        apple_vt::build_cv_pixel_buffer_meta(1920, 1080),
        SurfaceHandleMeta::CvPixelBuffer { io_surface_backed: true, .. }
    ));
    assert!(matches!(
        android_mc::build_ahardware_buffer_meta(1920, 1080),
        SurfaceHandleMeta::AHardwareBuffer { width: 1920, height: 1080, .. }
    ));
    assert!(matches!(
        win_mf::build_dxgi_handle_meta(1920, 1080, 42),
        SurfaceHandleMeta::DxgiSharedHandle { adapter_luid: 42, .. }
    ));
    assert!(matches!(
        linux_vaapi::build_dmabuf_meta(1920, 1080),
        SurfaceHandleMeta::DmaBufFd { width: 1920, height: 1080, .. }
    ));
    assert!(matches!(
        web_codecs::build_web_video_frame_meta(1920, 1080, pts_sample),
        SurfaceHandleMeta::WebVideoFrame { timestamp_us: 100_100, .. }
    ));

    let selected = select_best_backend();
    // On Linux CPU CI without /dev/dri/renderD128, select_best_backend falls back cleanly.
    #[cfg(target_os = "linux")]
    if !linux_vaapi::is_available() {
        assert_eq!(selected, HardwareBackendKind::SoftwareFallback);
    }

    // Roundtrip H.264, HEVC, and AV1 via the factory + explicit software fallback.
    for codec in [VideoCodecKind::H264, VideoCodecKind::Hevc, VideoCodecKind::Av1] {
        let width = 16_u32;
        let height = 16_u32;

        let mut encoder = create_video_encoder(VideoEncoderConfig {
            codec,
            width,
            height,
            fps_num: 30_000,
            fps_den: 1_001,
            bitrate_bps: 2_500_000,
            keyframe_interval: 2,
        })
        .expect("create encoder via factory");

        let mut decoder = create_video_decoder(VideoDecoderConfig {
            codec,
            width,
            height,
            extradata: Vec::new(),
        })
        .expect("create decoder via factory");

        let expected_enc_backend = if selected == HardwareBackendKind::AppleVideoToolbox
            && codec == VideoCodecKind::Av1
        {
            HardwareBackendKind::SoftwareFallback
        } else {
            selected
        };
        assert_eq!(encoder.backend_kind(), expected_enc_backend);
        assert_eq!(decoder.backend_kind(), selected);

        let mut packets: Vec<EncodedVideoPacket> = Vec::new();
        for idx in 0..4_i64 {
            let pts = RationalTime::from_frames(idx, 30_000, 1_001).expect("frame pts");
            let pixel = [(idx as u8) * 40 + 10, 0x55, 0xAA, 0xFF];
            let mut rgba8 = Vec::with_capacity((width * height * 4) as usize);
            for _ in 0..(width * height) {
                rgba8.extend_from_slice(&pixel);
            }
            let frame = DecodedVideoFrame {
                width,
                height,
                pts,
                surface: SurfaceHandleMeta::CpuStaging {
                    width,
                    height,
                    pixel_format: CpuPixelFormat::Rgba8,
                },
                rgba8: Some(rgba8),
                yuv420p: None,
            };
            let out = encoder.encode_frame(&frame).expect("encode frame");
            assert_eq!(out.len(), 1);
            assert_eq!(out[0].pts, pts);
            assert_eq!(out[0].dts, pts);
            assert_eq!(out[0].keyframe, idx % 2 == 0);
            assert_eq!(out[0].codec, codec);
            packets.extend(out);
        }
        packets.extend(encoder.flush().expect("flush encoder"));
        assert_eq!(packets.len(), 4);

        let mut decoded_frames = Vec::new();
        for pkt in &packets {
            let frames = decoder.submit_packet(pkt).expect("decode packet");
            decoded_frames.extend(frames);
        }
        decoded_frames.extend(decoder.flush().expect("flush decoder"));
        assert_eq!(decoded_frames.len(), 4);

        for (idx, frame) in decoded_frames.iter().enumerate() {
            let expected_pts = RationalTime::from_frames(idx as i64, 30_000, 1_001).expect("pts");
            assert_eq!(frame.pts, expected_pts);
            assert_eq!(frame.width, width);
            assert_eq!(frame.height, height);
            if selected == HardwareBackendKind::SoftwareFallback {
                let rgba = frame.rgba8.as_ref().expect("software frame should contain RGBA8");
                assert_eq!(&rgba[..4], &[(idx as u8) * 40 + 10, 0x55, 0xAA, 0xFF]);
            } else {
                assert!(frame.rgba8.is_none());
                assert!(matches!(
                    (selected, &frame.surface),
                    (HardwareBackendKind::AppleVideoToolbox, SurfaceHandleMeta::CvPixelBuffer { io_surface_backed: true, .. })
                        | (HardwareBackendKind::WindowsMediaFoundation, SurfaceHandleMeta::DxgiSharedHandle { .. })
                        | (HardwareBackendKind::LinuxVaApi, SurfaceHandleMeta::DmaBufFd { .. })
                        | (HardwareBackendKind::AndroidMediaCodec, SurfaceHandleMeta::AHardwareBuffer { .. })
                        | (HardwareBackendKind::WebCodecs, SurfaceHandleMeta::WebVideoFrame { .. })
                ));
            }
        }
    }

    // Explicit software fallback also rejects malformed packets during decode.
    let mut sw_dec = create_video_decoder_for_backend(
        HardwareBackendKind::SoftwareFallback,
        VideoDecoderConfig {
            codec: VideoCodecKind::H264,
            width: 16,
            height: 16,
            extradata: Vec::new(),
        },
    )
    .expect("create sw decoder");
    let bad_pkt = EncodedVideoPacket {
        pts: RationalTime::ZERO,
        dts: RationalTime::ZERO,
        keyframe: true,
        codec: VideoCodecKind::H264,
        payload: vec![0x00, 0x00, 0x00, 0x99, 0xE5], // truncated + forbidden bit
    };
    assert!(matches!(
        sw_dec.submit_packet(&bad_pkt),
        Err(ContainerError::Mp4Codec(_))
    ));

    // Explicit software encoder rejects mismatched frame dimensions.
    let mut sw_enc = create_video_encoder_for_backend(
        HardwareBackendKind::SoftwareFallback,
        VideoEncoderConfig {
            codec: VideoCodecKind::Av1,
            width: 32,
            height: 32,
            fps_num: 30,
            fps_den: 1,
            bitrate_bps: 1_000_000,
            keyframe_interval: 15,
        },
    )
    .expect("create sw encoder");
    let wrong_size = DecodedVideoFrame {
        width: 16,
        height: 16,
        pts: RationalTime::ZERO,
        surface: SurfaceHandleMeta::CpuStaging {
            width: 16,
            height: 16,
            pixel_format: CpuPixelFormat::Rgba8,
        },
        rgba8: None,
        yuv420p: None,
    };
    assert!(matches!(
        sw_enc.encode_frame(&wrong_size),
        Err(ContainerError::InvalidArgument(_))
    ));
}
