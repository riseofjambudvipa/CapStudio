// SPDX-License-Identifier: Apache-2.0
//! End-to-end security tests for CapStudio binary archive and emoji pack verification.

use std::collections::BTreeMap;

use capstudio_packaging::{
    ARCHIVE_MAGIC, ArchiveLimits, NormalizedArchivePath, PackagingError, PortableArchivePackager,
    unpack_and_verify, verify_emoji_pack,
};

#[test]
fn archive_roundtrip_and_merkle_tamper_detection() {
    let mut builder = PortableArchivePackager::new("project-sec-test", ArchiveLimits::default())
        .expect("packager initializes");
    builder
        .add_file("project.json", b"{\"title\":\"Clean\"}".to_vec())
        .expect("valid relative path");
    builder
        .add_file("assets/thumb.png", vec![0x89, b'P', b'N', b'G'])
        .expect("valid nested path");

    let (manifest, mut bytes) = builder.build_bytes().expect("archive builds");
    assert_eq!(manifest.entries.len(), 2);

    let unpacked = unpack_and_verify(&bytes, ArchiveLimits::default()).expect("valid archive");
    assert_eq!(unpacked.files.len(), 2);

    // Flip the final payload byte and assert SHA-256 / Merkle tamper detection.
    if let Some(last) = bytes.last_mut() {
        *last ^= 0xFF;
    }
    let err = unpack_and_verify(&bytes, ArchiveLimits::default()).expect_err("tamper must fail");
    assert!(
        matches!(err, PackagingError::ChecksumMismatch { .. } | PackagingError::InvalidArchive { .. }),
        "unexpected tamper error: {err:?}"
    );
}

#[test]
fn archive_rejects_oversized_manifest_length_header() {
    let mut crafted = Vec::with_capacity(16);
    crafted.extend_from_slice(ARCHIVE_MAGIC);
    // 32 MiB declared manifest exceeds 16 MiB cap before JSON deserialization.
    let huge_len: u32 = 32 * 1024 * 1024;
    crafted.extend_from_slice(&huge_len.to_be_bytes());
    crafted.extend_from_slice(b"{}");

    let err = unpack_and_verify(&crafted, ArchiveLimits::default())
        .expect_err("oversized manifest header must fail");
    assert!(matches!(err, PackagingError::SizeLimitExceeded { .. }));
}

#[test]
fn archive_path_guard_blocks_traversal_and_windows_devices() {
    for bad in [
        "../escape.txt",
        "assets/../../etc/passwd",
        "/etc/passwd",
        "C:\\Windows\\win.ini",
        "assets/CON.txt",
        "assets/bad\0name.png",
    ] {
        assert!(
            NormalizedArchivePath::parse(bad).is_err(),
            "unsafe archive path `{bad}` must be rejected"
        );
    }
}

#[test]
fn emoji_pack_rejects_gpl_license_and_oversized_manifest() {
    let gpl_manifest = br#"{
        "pack_id": "bad-pack",
        "display_name": "Bad Pack",
        "pack_version": "1.0",
        "license": "GPL-3.0",
        "assets": [{
            "codepoint": "1f525",
            "preview_path": "preview/1f525.webp",
            "preview_sha256": "deadbeef",
            "export_path": "export/1f525.png",
            "export_sha256": "deadbeef"
        }]
    }"#;
    let files = BTreeMap::new();
    let err = verify_emoji_pack(gpl_manifest, &files).expect_err("GPL pack must be rejected");
    assert!(matches!(err, PackagingError::InvalidEmojiPack { .. }));

    let oversized = vec![b' '; 16 * 1024 * 1024 + 1];
    let err = verify_emoji_pack(&oversized, &files).expect_err("oversized manifest must fail");
    assert!(matches!(err, PackagingError::SizeLimitExceeded { .. }));
}
