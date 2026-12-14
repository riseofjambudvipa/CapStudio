// SPDX-License-Identifier: Apache-2.0

//! CapStudio Zero-GPL MP4/fMP4 container abstraction (`shiguredo_mp4`) and crash-resilient
//! chunked export checkpoint resume engine.

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod checkpoint;
pub mod error;
pub mod mp4_init;

pub use checkpoint::{
    CHECKPOINT_SCHEMA_VERSION, CheckpointState, ChunkRecord, ChunkedExportSession, ExportJobConfig,
};
pub use error::{ContainerError, ContainerResult};
pub use mp4_init::{
    ContainerProfile, FtypSummary, decode_ftyp_box, encode_ftyp_box, inspect_leading_box_type,
    is_valid_fragment_leading_box,
};

#[cfg(test)]
mod tests {
    use std::fs;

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
}
