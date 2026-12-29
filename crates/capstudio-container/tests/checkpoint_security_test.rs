// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::fs;

use capstudio_container::{
    ChunkedExportSession, ContainerError, ContainerProfile, ExportJobConfig, encode_ftyp_box,
};
use tempfile::TempDir;

#[test]
fn checkpoint_rejects_path_traversal_and_absolute_chunk_filenames() {
    let temp = TempDir::new().expect("temp dir");
    let staging = temp.path().join("staging");
    let secret_file = temp.path().join("outside_secret.txt");
    fs::write(&secret_file, b"TOP_SECRET_DATA").expect("write secret");

    let cfg = ExportJobConfig {
        job_id: "job-sec-01".to_string(),
        total_chunks: 1,
        profile: ContainerProfile::FragmentedMp4,
    };
    {
        let mut session =
            ChunkedExportSession::open_or_create(&staging, cfg.clone()).expect("create session");
        let init = encode_ftyp_box(ContainerProfile::FragmentedMp4).expect("ftyp");
        session.write_init_segment(&init).expect("write init");
        let chunk = [0_u8, 0, 0, 12, b'm', b'o', b'o', b'f', 1, 2, 3, 4];
        session.commit_chunk(0, 1000, &chunk).expect("commit chunk");
    }

    // Tamper checkpoint.json with an absolute path escape and verify rejection.
    let ckpt_path = staging.join("checkpoint.json");
    let original = fs::read_to_string(&ckpt_path).expect("read checkpoint");
    let abs_tampered = original.replace(
        "chunk_000000.m4s",
        &secret_file.to_string_lossy().replace('\\', "\\\\"),
    );
    fs::write(&ckpt_path, &abs_tampered).expect("write tampered checkpoint");

    let err = ChunkedExportSession::open_or_create(&staging, cfg.clone())
        .expect_err("absolute chunk filename must be rejected");
    assert!(matches!(err, ContainerError::CheckpointCorrupted(_)));

    // Tamper checkpoint.json with relative parent traversal `../outside_secret.txt`.
    let rel_tampered = original.replace("chunk_000000.m4s", "../outside_secret.txt");
    fs::write(&ckpt_path, &rel_tampered).expect("write rel tampered checkpoint");
    let err2 = ChunkedExportSession::open_or_create(&staging, cfg.clone())
        .expect_err("relative traversal chunk filename must be rejected");
    assert!(matches!(err2, ContainerError::CheckpointCorrupted(_)));

    // Restore valid checkpoint and confirm positive resume still works.
    fs::write(&ckpt_path, &original).expect("restore valid checkpoint");
    let resumed =
        ChunkedExportSession::open_or_create(&staging, cfg).expect("valid checkpoint resumes");
    assert_eq!(resumed.state().completed_chunks.len(), 1);
}
