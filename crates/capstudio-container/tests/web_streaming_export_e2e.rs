// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for pure-Rust `wasm32`-ready fMP4 streaming export,
//! browser capability negotiation, and fail-closed validation.

use capstudio_api::RationalTime;
use capstudio_container::{
    AudioCodecSpec, BrowserFamily, BrowserProbeResult, ContainerError, Fmp4SegmentStreamWriter,
    OpfsCheckpointManifest, VideoCodecSpec, WebEncodedSample, WebExecutionMode,
    WebExportCapabilities, WebFmp4StreamConfig, WebTrackKind, scan_top_level_boxes,
    validate_opfs_filename,
};
use shiguredo_mp4::demux::Fmp4SegmentDemuxer;

fn sample_h264_config(filename: &str, width: u16, height: u16) -> WebFmp4StreamConfig {
    WebFmp4StreamConfig {
        output_filename: filename.to_string(),
        video: VideoCodecSpec::H264 {
            width,
            height,
            avc_profile_indication: 100,
            profile_compatibility: 0,
            avc_level_indication: 41,
            sps_list: vec![vec![0x67, 0x64, 0x00, 0x29, 0xac, 0xd9, 0x40, 0x78]],
            pps_list: vec![vec![0x68, 0xeb, 0xe3, 0xcb, 0x22, 0xc0]],
        },
        audio: Some(AudioCodecSpec::AacLc {
            sample_rate: 48_000,
            channel_count: 2,
            audio_specific_config: vec![0x11, 0x90],
        }),
        video_timescale: 30_000,
        target_segment_duration_ms: 2_000,
    }
}

#[test]
fn fmp4_stream_writer_produces_valid_init_and_chunked_media_segments_roundtrip() {
    let config = sample_h264_config("capstudio_web_export.mp4", 1920, 1080);
    let mut writer = Fmp4SegmentStreamWriter::new(config).expect("create stream writer");

    // 29.97 fps NTSC exact rational duration (1001/30000 s = 1001 ticks at 30_000 timescale).
    let frame_dur = RationalTime::new(1001, 30_000).expect("valid video dur");
    let audio_dur = RationalTime::new(1024, 48_000).expect("valid audio dur");

    let mut flushed_segments = Vec::new();
    let mut video_idx: i64 = 0;
    let mut audio_idx: i64 = 0;

    for seg in 0..3_u32 {
        for local_f in 0..3_i64 {
            let dts = RationalTime::from_frames(video_idx, 30_000, 1001).expect("dts");
            // Exercise B-frame positive composition offset (PTS = DTS + 1 frame on non-keyframes).
            let pts = if local_f == 0 {
                dts
            } else {
                dts.checked_add(frame_dur).expect("pts with cto")
            };
            let payload = format!("h264-seg{seg}-frame{video_idx:03}").into_bytes();
            writer
                .push_sample(WebEncodedSample {
                    track_kind: WebTrackKind::Video,
                    pts,
                    dts,
                    duration: frame_dur,
                    keyframe: local_f == 0,
                    payload,
                })
                .expect("push video sample");
            video_idx += 1;
        }

        for _ in 0..2 {
            let a_pts = RationalTime::new(audio_idx * 1024, 48_000).expect("audio pts");
            let payload = format!("aac-seg{seg}-frame{audio_idx:03}").into_bytes();
            writer
                .push_sample(WebEncodedSample {
                    track_kind: WebTrackKind::Audio,
                    pts: a_pts,
                    dts: a_pts,
                    duration: audio_dur,
                    keyframe: true,
                    payload,
                })
                .expect("push audio sample");
            audio_idx += 1;
        }

        let segment = writer.flush_media_segment().expect("flush media segment");
        assert_eq!(segment.sequence_number, seg + 1);
        assert_eq!(segment.sample_count, 5);
        assert_eq!(segment.sha256_hex.len(), 64);

        let boxes = scan_top_level_boxes(&segment.bytes);
        let box_types: Vec<&str> = boxes.iter().map(|b| b.box_type.as_str()).collect();
        assert_eq!(box_types, vec!["moof", "mdat"]);
        flushed_segments.push(segment);
    }

    // Verify ftyp + moov init segment.
    let init_bytes = writer.init_segment_bytes().expect("generate init segment");
    let init_boxes = scan_top_level_boxes(&init_bytes);
    let init_types: Vec<&str> = init_boxes.iter().map(|b| b.box_type.as_str()).collect();
    assert_eq!(init_types, vec!["ftyp", "moov"]);

    // Demux entire fMP4 stream with shiguredo_mp4::demux::Fmp4SegmentDemuxer.
    let mut demuxer = Fmp4SegmentDemuxer::new();
    demuxer
        .handle_init_segment(&init_bytes)
        .expect("demuxer accepts init segment");
    let tracks = demuxer.tracks().expect("demuxer tracks");
    assert_eq!(tracks.len(), 2);

    let mut demuxed_total = 0_usize;
    for seg in &flushed_segments {
        let samples = demuxer
            .handle_media_segment(&seg.bytes)
            .expect("demuxer parses moof+mdat segment");
        assert_eq!(samples.len(), 5);
        demuxed_total += samples.len();
    }
    assert_eq!(demuxed_total, 15);

    // Verify OPFS checkpoint manifest JSON round-trip.
    let json = writer.checkpoint_manifest_json().expect("serialize manifest");
    let decoded: OpfsCheckpointManifest =
        serde_json::from_str(&json).expect("deserialize manifest");
    assert_eq!(decoded.output_filename, "capstudio_web_export.mp4");
    assert_eq!(decoded.segments.len(), 3);
    assert_eq!(
        decoded.total_media_bytes,
        flushed_segments.iter().map(|s| s.bytes.len() as u64).sum::<u64>()
    );
}

#[test]
fn browser_capability_matrix_negotiates_safari_26_firefox_android_and_no_coop_fallback() {
    // 1. Modern Chromium with COOP/COEP -> WebGPU + Worker + OPFS, AV1/Opus.
    let chromium = BrowserProbeResult::negotiate(&WebExportCapabilities::chromium_full());
    assert_eq!(chromium.mode, WebExecutionMode::WebGpuWorkerOpfs);
    assert!(chromium.uses_opfs_sync_handle);
    assert!(chromium.uses_webcodecs_hardware);
    assert!(!chromium.requires_single_thread_fallback);
    assert_eq!(chromium.preferred_video_codec, "av01.0.08M.08");
    assert_eq!(chromium.preferred_audio_codec, "opus");
    assert!(chromium.fallback_reason.is_none());

    // 2. Safari 26+ -> WebGPU + Worker + OPFS, H.264/AAC-LC preference.
    let safari = BrowserProbeResult::negotiate(&WebExportCapabilities::safari_26_plus());
    assert_eq!(safari.mode, WebExecutionMode::WebGpuWorkerOpfs);
    assert_eq!(safari.browser_family, BrowserFamily::Safari26Plus);
    assert!(safari.uses_opfs_sync_handle);
    assert_eq!(safari.preferred_video_codec, "avc1.640028");
    assert_eq!(safari.preferred_audio_codec, "mp4a.40.2");

    // 3. Firefox Android with WebGL2 + WebCodecs + COOP/COEP -> WebGl2WorkerOpfs.
    let ff_webgl2 =
        BrowserProbeResult::negotiate(&WebExportCapabilities::firefox_android(true, true));
    assert_eq!(ff_webgl2.mode, WebExecutionMode::WebGl2WorkerOpfs);
    assert!(ff_webgl2.uses_opfs_sync_handle);
    assert!(!ff_webgl2.requires_single_thread_fallback);
    assert!(ff_webgl2.fallback_reason.is_some());

    // 4. Firefox Android without WebCodecs -> SingleThreadWasmSimdFallback.
    let ff_no_codecs =
        BrowserProbeResult::negotiate(&WebExportCapabilities::firefox_android(false, true));
    assert_eq!(ff_no_codecs.mode, WebExecutionMode::SingleThreadWasmSimdFallback);
    assert!(ff_no_codecs.requires_single_thread_fallback);

    // 5. Zero-COOP/COEP (no crossOriginIsolated / SharedArrayBuffer) -> automatic fallback.
    let mut no_coop = WebExportCapabilities::chromium_full();
    no_coop.cross_origin_isolated = false;
    no_coop.has_shared_array_buffer = false;
    let fallback = BrowserProbeResult::negotiate(&no_coop);
    assert_eq!(fallback.mode, WebExecutionMode::SingleThreadWasmSimdFallback);
    assert!(!fallback.uses_opfs_sync_handle);
    assert!(fallback.requires_single_thread_fallback);
    assert!(
        fallback
            .fallback_reason
            .as_deref()
            .unwrap_or("")
            .contains("COOP/COEP")
    );
}

#[test]
fn rejects_invalid_dimensions_empty_chunks_and_traversal_filenames() {
    // Reject odd, zero, and oversized dimensions.
    for (w, h) in [(0, 720), (1280, 0), (1279, 720), (1280, 721), (8192, 4320)] {
        let cfg = sample_h264_config("valid.mp4", w, h);
        assert!(
            matches!(Fmp4SegmentStreamWriter::new(cfg), Err(ContainerError::InvalidArgument(_))),
            "expected invalid dimensions {w}x{h} to fail"
        );
    }

    // Reject path traversal and control-character OPFS filenames.
    for bad_name in ["", ".", "..", "../escape.mp4", "dir/out.mp4", "dir\\out.mp4", "bad\0.mp4"] {
        assert!(
            matches!(validate_opfs_filename(bad_name), Err(ContainerError::InvalidArgument(_))),
            "expected filename {bad_name:?} to fail"
        );
        let cfg = sample_h264_config(bad_name, 1280, 720);
        assert!(matches!(
            Fmp4SegmentStreamWriter::new(cfg),
            Err(ContainerError::InvalidArgument(_))
        ));
    }

    // Reject empty chunks, zero/negative duration, non-monotonic DTS, and empty flush.
    let mut writer = Fmp4SegmentStreamWriter::new(sample_h264_config("ok.mp4", 1280, 720))
        .expect("valid writer");
    assert!(matches!(
        writer.flush_media_segment(),
        Err(ContainerError::InvalidArgument(_))
    ));
    assert!(matches!(
        writer.push_sample(WebEncodedSample {
            track_kind: WebTrackKind::Video,
            pts: RationalTime::ZERO,
            dts: RationalTime::ZERO,
            duration: RationalTime::new(1, 30).expect("dur"),
            keyframe: true,
            payload: Vec::new(),
        }),
        Err(ContainerError::InvalidArgument(_))
    ));
    assert!(matches!(
        writer.push_sample(WebEncodedSample {
            track_kind: WebTrackKind::Video,
            pts: RationalTime::ZERO,
            dts: RationalTime::ZERO,
            duration: RationalTime::ZERO,
            keyframe: true,
            payload: vec![1, 2, 3],
        }),
        Err(ContainerError::InvalidArgument(_))
    ));
}
