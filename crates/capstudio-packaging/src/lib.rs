// SPDX-License-Identifier: Apache-2.0

//! `capstudio-packaging`: Portable `.capstudio` project archive packager and `ADR-005`
//! Ultra-HD Emoji Pack installer with `typed-path` Zip-Slip protection, deterministic
//! sorting, and SHA-256 verification.

pub mod archive;
pub mod emoji_pack;
pub mod error;
pub mod path_guard;

pub use archive::{
    ARCHIVE_MAGIC, ArchiveEntryRecord, ArchiveLimits, CapStudioArchiveManifest,
    PortableArchivePackager, UnpackedArchive, sha256_hex, unpack_and_verify,
};
pub use emoji_pack::{EmojiAssetEntry, EmojiPackManifest, VerifiedEmojiPack, verify_emoji_pack};
pub use error::{PackagingError, PackagingResult};
pub use path_guard::NormalizedArchivePath;

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn portable_archive_is_bit_exact_deterministic_regardless_of_insertion_order() {
        let mut pack_a =
            PortableArchivePackager::new("proj-alpha", ArchiveLimits::default()).unwrap();
        pack_a
            .add_file("media/video.mp4", b"video-bytes-01".to_vec())
            .unwrap();
        pack_a
            .add_file("project.sqlite", b"sqlite-header".to_vec())
            .unwrap();
        pack_a
            .add_file("captions/hi.srt", b"1\n00:00:00,000 --> 00:00:01,000\nHi\n".to_vec())
            .unwrap();

        let mut pack_b =
            PortableArchivePackager::new("proj-alpha", ArchiveLimits::default()).unwrap();
        pack_b
            .add_file("captions/hi.srt", b"1\n00:00:00,000 --> 00:00:01,000\nHi\n".to_vec())
            .unwrap();
        pack_b
            .add_file("project.sqlite", b"sqlite-header".to_vec())
            .unwrap();
        pack_b
            .add_file("media/video.mp4", b"video-bytes-01".to_vec())
            .unwrap();

        let (manifest_a, bytes_a) = pack_a.build_bytes().unwrap();
        let (manifest_b, bytes_b) = pack_b.build_bytes().unwrap();
        assert_eq!(manifest_a, manifest_b);
        assert_eq!(bytes_a, bytes_b);

        let unpacked = unpack_and_verify(&bytes_a, ArchiveLimits::default()).unwrap();
        assert_eq!(unpacked.files.len(), 3);
        let paths: Vec<&str> = unpacked.files.keys().map(NormalizedArchivePath::as_str).collect();
        assert_eq!(paths, vec!["captions/hi.srt", "media/video.mp4", "project.sqlite"]);

        // Flip 1 byte in the payload -> must fail with ChecksumMismatch
        let mut tampered = bytes_a.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0xFF;
        assert!(matches!(
            unpack_and_verify(&tampered, ArchiveLimits::default()).unwrap_err(),
            PackagingError::ChecksumMismatch { .. }
        ));

        // Tamper with manifest.project_id without updating archive_digest_hex -> ChecksumMismatch
        let mut bad_proj_manifest = manifest_a.clone();
        bad_proj_manifest.project_id = "proj-evil".to_owned();
        let bad_proj_bytes = rebuild_with_manifest(&bytes_a, &bad_proj_manifest);
        assert!(matches!(
            unpack_and_verify(&bad_proj_bytes, ArchiveLimits::default()).unwrap_err(),
            PackagingError::ChecksumMismatch { .. }
        ));

        // Tamper with manifest.archive_digest_hex -> ChecksumMismatch
        let mut bad_digest_manifest = manifest_a.clone();
        bad_digest_manifest.archive_digest_hex = "0".repeat(64);
        let bad_digest_bytes = rebuild_with_manifest(&bytes_a, &bad_digest_manifest);
        assert!(matches!(
            unpack_and_verify(&bad_digest_bytes, ArchiveLimits::default()).unwrap_err(),
            PackagingError::ChecksumMismatch { .. }
        ));

        // Unsupported format_version -> InvalidArchive
        let mut bad_ver_manifest = manifest_a;
        bad_ver_manifest.format_version = "99.0".to_owned();
        let bad_ver_bytes = rebuild_with_manifest(&bytes_a, &bad_ver_manifest);
        assert!(matches!(
            unpack_and_verify(&bad_ver_bytes, ArchiveLimits::default()).unwrap_err(),
            PackagingError::InvalidArchive { .. }
        ));
    }

    fn rebuild_with_manifest(original: &[u8], manifest: &CapStudioArchiveManifest) -> Vec<u8> {
        let orig_len =
            u32::from_be_bytes([original[8], original[9], original[10], original[11]]) as usize;
        let payload = &original[12 + orig_len..];
        let json = serde_json::to_vec(manifest).unwrap();
        let mut out = Vec::with_capacity(12 + json.len() + payload.len());
        out.extend_from_slice(ARCHIVE_MAGIC);
        out.extend_from_slice(&(json.len() as u32).to_be_bytes());
        out.extend_from_slice(&json);
        out.extend_from_slice(payload);
        out
    }

    #[test]
    fn path_guard_blocks_zip_slip_drive_prefixes_reserved_names_and_zip_bombs() {
        for malicious in [
            "../escape.txt",
            "assets/../../etc/passwd",
            "/etc/shadow",
            "C:\\Windows\\System32\\cmd.exe",
            "\\\\server\\share\\evil.dll",
            "dir/CON.txt",
            "bad\0name.png",
        ] {
            let err = NormalizedArchivePath::parse(malicious)
                .expect_err(&format!("malicious path `{malicious}` must be rejected"));
            assert!(matches!(
                err,
                PackagingError::ZipSlipDetected { .. } | PackagingError::InvalidArchivePath { .. }
            ));
        }

        // Zip-bomb byte limit guard
        let tiny_limits = ArchiveLimits {
            max_entries: 2,
            max_total_bytes: 16,
        };
        let mut pack = PortableArchivePackager::new("proj-bomb", tiny_limits).unwrap();
        let err = pack
            .add_file("huge.bin", vec![0u8; 32])
            .expect_err("oversized payload must be blocked");
        assert!(matches!(err, PackagingError::SizeLimitExceeded { .. }));
    }

    #[test]
    fn emoji_pack_verifier_accepts_valid_uhd_pack_and_rejects_gpl_or_tampered_assets() {
        let preview_bytes = b"webp-preview-fire".to_vec();
        let export_bytes = b"uhd-png-export-fire".to_vec();

        let manifest = EmojiPackManifest {
            pack_id: "fluent-3d-uhd".to_owned(),
            display_name: "Fluent 3D UHD".to_owned(),
            pack_version: "1.0".to_owned(),
            license: "MIT".to_owned(),
            assets: vec![EmojiAssetEntry {
                codepoint: "1f525".to_owned(),
                preview_path: "preview/1f525.webp".to_owned(),
                preview_sha256: sha256_hex(&preview_bytes),
                export_path: "export/1f525.png".to_owned(),
                export_sha256: sha256_hex(&export_bytes),
            }],
        };

        let mut files = BTreeMap::new();
        files.insert(
            NormalizedArchivePath::parse("preview/1f525.webp").unwrap(),
            preview_bytes,
        );
        files.insert(
            NormalizedArchivePath::parse("export/1f525.png").unwrap(),
            export_bytes,
        );

        let verified = verify_emoji_pack(&serde_json::to_vec(&manifest).unwrap(), &files)
            .expect("valid MIT emoji pack must verify");
        assert_eq!(verified.verified_files.len(), 2);

        // GPL license must be rejected by Zero-GPL policy
        let mut gpl_manifest = manifest.clone();
        gpl_manifest.license = "GPL-3.0-only".to_owned();
        assert!(matches!(
            verify_emoji_pack(&serde_json::to_vec(&gpl_manifest).unwrap(), &files).unwrap_err(),
            PackagingError::InvalidEmojiPack { .. }
        ));

        // Zip-Slip path inside pack.json must be rejected
        let mut evil_manifest = manifest;
        evil_manifest.assets[0].export_path = "../outside/1f525.png".to_owned();
        assert!(matches!(
            verify_emoji_pack(&serde_json::to_vec(&evil_manifest).unwrap(), &files).unwrap_err(),
            PackagingError::ZipSlipDetected { .. }
        ));
    }
}
