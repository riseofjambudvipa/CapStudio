// SPDX-License-Identifier: Apache-2.0

//! CapStudio Zero-GPL MP4/fMP4 container abstraction (`shiguredo_mp4`) and crash-resilient
//! chunked export checkpoint resume engine.

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod checkpoint;
pub mod error;
pub mod hdr10plus_meta;
pub mod hdr_boxes;
pub mod hdr_negotiator;
pub mod hw_codec;
pub mod mp4_init;
pub mod mp4_pipeline;
pub mod probe;
pub mod proxy_pipeline;
pub mod rate_control_planner;
pub mod streaming_mp4;
pub mod streaming_mp4_reader;
pub mod web_streaming_export;

pub use proxy_pipeline::*;
pub use rate_control_planner::{
    AbrRungTarget, MAX_PROBES_PER_SCENE, PlannedAbrRung, RateControlCodec,
    SceneProbePoint, SceneRateControlInput, SceneRateControlPlan,
    plan_perceptual_abr_ladder, select_highest_sad_frame,
};

pub use checkpoint::{
    CHECKPOINT_SCHEMA_VERSION, CheckpointState, ChunkRecord, ChunkedExportSession, ExportJobConfig,
};
pub use error::{ContainerError, ContainerResult};
pub use hdr10plus_meta::{
    HDR10PLUS_APP_ID, HDR10PLUS_APP_VERSION, HDR10PLUS_COUNTRY_CODE, HDR10PLUS_PROVIDER_CODE,
    HDR10PLUS_PROVIDER_ORIENTED_CODE, Hdr10PlusMetadata, MAX_HDR10PLUS_BEZIER_ANCHORS,
    MAX_HDR10PLUS_NITS,
};
pub use hdr_boxes::{
    CLLI_BOX_SIZE, COLR_NCLX_BOX_SIZE, COLOR_PRIMARIES_BT2020, COLOR_PRIMARIES_BT709,
    ColrNclxBox, ContentLightLevelInfoBox, Hdr10EncoderNegotiator, Hdr10NegotiatedProfile,
    Hdr10NegotiationRequest, HdrCapabilityProbe, HdrEncoderBackend, HdrPixelFormat,
    HdrTargetPlatform, HdrTransferFunction, LICENSE_GPU_VIDEO_MIT, LUMINANCE_UNITS_PER_NIT,
    MATRIX_BT2020_NCL, MATRIX_BT709, MAX_CHROMA_COORD_UNITS, MDCV_BOX_SIZE,
    MasteringDisplayColorVolumeBox, TRANSFER_BT709, TRANSFER_HLG_ARIB_B67, TRANSFER_PQ_ST2084,
    TRANSFER_SRGB,
};
pub use mp4_init::{
    ContainerProfile, FtypSummary, decode_ftyp_box, encode_ftyp_box, inspect_leading_box_type,
    is_valid_fragment_leading_box,
};
pub use mp4_pipeline::{
    DemuxedSample, DemuxedTrackSummary, EncodedAudioPacket, EncodedVideoPacket, Mp4ExportConfig,
    Mp4MediaDemuxer, Mp4MediaMuxer,
};
pub use probe::{
    Mp4BoxSummary, Mp4ProbeSummary, Mp4TrackProbe, probe_mp4_bytes, probe_mp4_file,
    scan_top_level_boxes,
};
pub use streaming_mp4::{
    AudioCodecSpec, StreamingAudioSample, StreamingDemuxedSample, StreamingMp4Config,
    StreamingMp4Reader, StreamingMp4Writer, StreamingTrackSummary, StreamingVideoSample,
    VideoCodecSpec,
};
pub use web_streaming_export::{
    BrowserFamily, BrowserProbeResult, FlushedMediaSegment, Fmp4SegmentStreamWriter,
    OpfsCheckpointManifest, OpfsSegmentCheckpoint, WebEncodedSample, WebExecutionMode,
    WebExportCapabilities, WebFmp4StreamConfig, WebTrackKind, validate_opfs_filename,
};

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use tempfile::TempDir;

    use super::*;

    fn synthetic_moof_chunk(chunk_index: u32) -> Vec<u8> {
        let payload = format!("capstudio-fragment-{chunk_index:06}");
        let payload_bytes = payload.as_bytes();
        let total_size = (8 + payload_bytes.len()) as u32;

        let mut box_bytes = Vec::with_capacity(total_size as usize);
        box_bytes.extend_from_slice(&total_size.to_be_bytes());
        box_bytes.extend_from_slice(b"moof");
        box_bytes.extend_from_slice(payload_bytes);
        box_bytes
    }

    #[test]
    fn ftyp_round_trip_encodes_and_decodes_fragmented_profile() {
        let encoded = encode_ftyp_box(ContainerProfile::FragmentedMp4).expect("encode ftyp");
        let summary = decode_ftyp_box(&encoded).expect("decode ftyp");

        assert_eq!(&summary.major_brand, b"iso5");
        assert_eq!(summary.minor_version, 512);
        assert!(summary.compatible_brands.contains(b"iso6"));
        assert!(summary.compatible_brands.contains(b"mp41"));
        assert_eq!(summary.encoded_bytes, encoded.len());
    }

    #[test]
    fn chunked_export_resumes_from_87_percent_after_crash_and_finalizes_atomically() {
        let temp_dir = TempDir::new().expect("create temp dir");
        let staging_dir = temp_dir.path().join("staging");
        let output_path = temp_dir.path().join("exports").join("final_video.mp4");

        let config = ExportJobConfig {
            job_id: "export-demo-100".to_string(),
            total_chunks: 100,
            profile: ContainerProfile::FragmentedMp4,
        };

        let init_bytes = encode_ftyp_box(ContainerProfile::FragmentedMp4).expect("encode init");
        let mut expected_final = init_bytes.clone();

        // Phase 1: Render 87% of chunks and simulate an abrupt crash (drop session).
        {
            let mut session =
                ChunkedExportSession::open_or_create(&staging_dir, config.clone())
                    .expect("create session");
            session
                .write_init_segment(&init_bytes)
                .expect("write init segment");

            for idx in 0..87 {
                let chunk = synthetic_moof_chunk(idx);
                expected_final.extend_from_slice(&chunk);
                session
                    .commit_chunk(idx, 1_000, &chunk)
                    .expect("commit chunk");
            }

            assert!((session.progress_percent() - 87.0).abs() < f64::EPSILON);
            assert_eq!(session.next_pending_chunk(), Some(87));
        }

        // Phase 2: Reopen from staging directory, resume 87..100, and finalize.
        {
            let mut resumed =
                ChunkedExportSession::open_or_create(&staging_dir, config)
                    .expect("resume session");
            assert!((resumed.progress_percent() - 87.0).abs() < f64::EPSILON);
            assert_eq!(resumed.next_pending_chunk(), Some(87));
            assert_eq!(resumed.missing_chunks().len(), 13);

            for idx in 87..100 {
                let chunk = synthetic_moof_chunk(idx);
                expected_final.extend_from_slice(&chunk);
                resumed
                    .commit_chunk(idx, 1_000, &chunk)
                    .expect("commit resumed chunk");
            }

            assert!((resumed.progress_percent() - 100.0).abs() < f64::EPSILON);
            assert_eq!(resumed.next_pending_chunk(), None);

            let bytes_written = resumed.finalize(&output_path).expect("finalize export");
            assert_eq!(bytes_written as usize, expected_final.len());
            assert!(resumed.state().finalized);
        }

        let actual_final = fs::read(&output_path).expect("read final mp4");
        assert_eq!(actual_final, expected_final);
        let decoded_ftyp = decode_ftyp_box(&actual_final).expect("decode final ftyp");
        assert_eq!(&decoded_ftyp.major_brand, b"iso5");
    }

    #[test]
    fn tampered_chunk_is_rejected_on_resume_with_integrity_mismatch() {
        let temp_dir = TempDir::new().expect("create temp dir");
        let staging_dir = temp_dir.path().join("staging");

        let config = ExportJobConfig {
            job_id: "export-tamper-check".to_string(),
            total_chunks: 4,
            profile: ContainerProfile::CmafFragmented,
        };

        let init_bytes = encode_ftyp_box(ContainerProfile::CmafFragmented).expect("encode init");
        {
            let mut session =
                ChunkedExportSession::open_or_create(&staging_dir, config.clone())
                    .expect("create session");
            session.write_init_segment(&init_bytes).expect("write init");
            session
                .commit_chunk(0, 500, &synthetic_moof_chunk(0))
                .expect("commit chunk 0");
        }

        // Corrupt chunk 0 on disk.
        let chunk_path = staging_dir.join("chunk_000000.m4s");
        let mut corrupted = fs::read(&chunk_path).expect("read chunk 0");
        corrupted[8] ^= 0xff;
        fs::write(&chunk_path, corrupted).expect("write corrupted chunk");

        let err = ChunkedExportSession::open_or_create(&staging_dir, config)
            .expect_err("corrupted chunk must fail verification");
        assert!(matches!(err, ContainerError::IntegrityMismatch { .. }));
    }

    #[test]
    fn premature_finalize_and_invalid_inputs_are_rejected() {
        let temp_dir = TempDir::new().expect("create temp dir");
        let staging_dir = temp_dir.path().join("staging");
        let output_path = temp_dir.path().join("incomplete.mp4");

        let config = ExportJobConfig {
            job_id: "export-negative".to_string(),
            total_chunks: 3,
            profile: ContainerProfile::StandardMp4,
        };

        let mut session =
            ChunkedExportSession::open_or_create(&staging_dir, config).expect("create session");

        // Reject invalid init segment bytes.
        let bad_init = session.write_init_segment(b"not-an-mp4");
        assert!(matches!(bad_init, Err(ContainerError::Mp4Codec(_))));

        // Reject out-of-range chunk index.
        let bad_index = session.commit_chunk(3, 500, &synthetic_moof_chunk(3));
        assert!(matches!(bad_index, Err(ContainerError::ChunkOutOfRange { .. })));

        // Reject non-fragment leading box (e.g. arbitrary unknown fourcc).
        let mut bad_box = Vec::new();
        bad_box.extend_from_slice(&12_u32.to_be_bytes());
        bad_box.extend_from_slice(b"junk");
        bad_box.extend_from_slice(b"data");
        let bad_chunk = session.commit_chunk(0, 500, &bad_box);
        assert!(matches!(bad_chunk, Err(ContainerError::Mp4Codec(_))));

        // Reject finalize before init + all chunks are committed.
        let premature = session.finalize(&output_path);
        assert!(matches!(
            premature,
            Err(ContainerError::IncompleteExport {
                completed: 0,
                total: 3,
                init_present: false,
            })
        ));
    }

    #[test]
    fn real_mp4_mux_demux_and_time_seek_scrub_roundtrip_on_disk() {
        let temp_dir = TempDir::new().expect("create temp dir");
        let mp4_path = temp_dir.path().join("renders").join("capstudio_av1_opus.mp4");

        let config = Mp4ExportConfig {
            width: 1280,
            height: 720,
            video_timescale: 30_000,
            audio_sample_rate: 48_000,
            audio_channels: 2,
            expected_video_samples: 6,
            expected_audio_samples: 6,
        };

        let mut muxer = Mp4MediaMuxer::new(config).expect("create mp4 muxer");
        for idx in 0..6_u32 {
            let video_payload = format!("av1-obu-frame-{idx:02}-payload").into_bytes();
            muxer
                .push_video_packet(&EncodedVideoPacket {
                    duration_ticks: 1_000, // 33.33ms per frame (30fps)
                    keyframe: idx % 3 == 0,
                    payload: video_payload,
                })
                .expect("push video packet");

            let audio_payload = format!("opus-frame-{idx:02}").into_bytes();
            muxer
                .push_audio_packet(&EncodedAudioPacket {
                    duration_ticks: 1_600, // ~33.33ms at 48kHz
                    payload: audio_payload,
                })
                .expect("push audio packet");
        }

        let written = muxer.finalize_to_file(&mp4_path).expect("write real mp4");
        assert!(written > 200);
        assert!(mp4_path.exists());

        // Reopen from disk, verify valid ftyp + tracks + samples.
        let raw_mp4 = fs::read(&mp4_path).expect("read exported mp4");
        let ftyp = decode_ftyp_box(&raw_mp4).expect("decode real mp4 ftyp");
        assert!(ftyp.encoded_bytes >= 16);

        let mut demuxer = Mp4MediaDemuxer::open_file(&mp4_path).expect("open real mp4 demuxer");
        let tracks = demuxer.tracks().expect("read mp4 tracks");
        assert_eq!(tracks.len(), 2);
        assert!(tracks.iter().any(|t| t.kind == "video" && t.timescale == 30_000));
        assert!(tracks.iter().any(|t| t.kind == "audio" && t.timescale == 48_000));

        let mut video_count = 0_usize;
        let mut audio_count = 0_usize;
        while let Some(sample) = demuxer.next_sample().expect("next sample") {
            match sample.kind.as_str() {
                "video" => {
                    assert!(sample.payload.starts_with(b"av1-obu-frame-"));
                    video_count += 1;
                }
                "audio" => {
                    assert!(sample.payload.starts_with(b"opus-frame-"));
                    audio_count += 1;
                }
                other => panic!("unexpected track kind: {other}"),
            }
        }
        assert_eq!(video_count, 6);
        assert_eq!(audio_count, 6);

        // Seek/scrub to 100ms (second keyframe at idx=3) and verify demuxer resumes cleanly.
        demuxer
            .seek(Duration::from_millis(100))
            .expect("seek to 100ms");
        let after_seek = demuxer
            .next_sample()
            .expect("sample after seek")
            .expect("expected sample after seek");
        assert!(!after_seek.payload.is_empty());
    }

    #[test]
    fn mp4_pipeline_rejects_invalid_dimensions_empty_packets_and_corrupt_streams() {
        // Odd video dimension must fail validation.
        let bad_cfg = Mp4ExportConfig {
            width: 1279,
            height: 720,
            video_timescale: 30_000,
            audio_sample_rate: 48_000,
            audio_channels: 2,
            expected_video_samples: 1,
            expected_audio_samples: 1,
        };
        assert!(matches!(
            Mp4MediaMuxer::new(bad_cfg),
            Err(ContainerError::InvalidArgument(_))
        ));

        // Empty packet payload must fail.
        let valid_cfg = Mp4ExportConfig {
            width: 640,
            height: 360,
            video_timescale: 30_000,
            audio_sample_rate: 48_000,
            audio_channels: 2,
            expected_video_samples: 1,
            expected_audio_samples: 1,
        };
        let mut muxer = Mp4MediaMuxer::new(valid_cfg).expect("create muxer");
        assert!(matches!(
            muxer.push_video_packet(&EncodedVideoPacket {
                duration_ticks: 1_000,
                keyframe: true,
                payload: Vec::new(),
            }),
            Err(ContainerError::InvalidArgument(_))
        ));

        // Finalizing with zero samples must fail.
        assert!(matches!(
            muxer.finalize_bytes(),
            Err(ContainerError::InvalidArgument(_))
        ));

        // Opening truncated/garbage bytes in demuxer must fail cleanly.
        assert!(matches!(
            Mp4MediaDemuxer::from_bytes(b"corrupt-not-an-mp4-stream".to_vec()),
            Err(ContainerError::Mp4Codec(_) | ContainerError::InvalidArgument(_))
        ));
    }
}
