// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use capstudio_packaging::{
    EmojiAssetEntry, EmojiPackManifest, NormalizedArchivePath, sha256_hex, verify_emoji_pack,
};

#[test]
fn normalized_archive_path_deserialize_blocks_zip_slip() {
    let ok: NormalizedArchivePath =
        serde_json::from_str("\"assets/fire.png\"").expect("valid relative path must deserialize");
    assert_eq!(ok.as_str(), "assets/fire.png");

    let traversal = serde_json::from_str::<NormalizedArchivePath>("\"../../etc/passwd\"");
    assert!(traversal.is_err(), "Deserialize must reject Zip-Slip traversal");

    let win_drive = serde_json::from_str::<NormalizedArchivePath>("\"C:\\\\Windows\\\\win.ini\"");
    assert!(win_drive.is_err(), "Deserialize must reject Windows drive paths");
}

#[test]
fn emoji_pack_rejects_bad_version_duplicates_and_extra_files() {
    let preview = b"webp-preview".to_vec();
    let export = b"png-export".to_vec();
    let manifest = EmojiPackManifest {
        pack_id: "test-pack".to_owned(),
        display_name: "Test Pack".to_owned(),
        pack_version: "1.0".to_owned(),
        license: "MIT".to_owned(),
        assets: vec![EmojiAssetEntry {
            codepoint: "1f525".to_owned(),
            preview_path: "preview/1f525.webp".to_owned(),
            preview_sha256: sha256_hex(&preview),
            export_path: "export/1f525.png".to_owned(),
            export_sha256: sha256_hex(&export),
        }],
    };
    let mut files = BTreeMap::new();
    files.insert(
        NormalizedArchivePath::parse("preview/1f525.webp").expect("valid"),
        preview.clone(),
    );
    files.insert(
        NormalizedArchivePath::parse("export/1f525.png").expect("valid"),
        export,
    );

    assert!(verify_emoji_pack(&serde_json::to_vec(&manifest).expect("json"), &files).is_ok());

    let mut bad_ver = manifest.clone();
    bad_ver.pack_version = "2.0".to_owned();
    assert!(verify_emoji_pack(&serde_json::to_vec(&bad_ver).expect("json"), &files).is_err());

    let mut dup_manifest = manifest.clone();
    dup_manifest.assets[0].export_path = "preview/1f525.webp".to_owned();
    dup_manifest.assets[0].export_sha256 = sha256_hex(&preview);
    assert!(verify_emoji_pack(&serde_json::to_vec(&dup_manifest).expect("json"), &files).is_err());

    let mut extra_files = files;
    extra_files.insert(
        NormalizedArchivePath::parse("smuggled/payload.bin").expect("valid"),
        b"unverified".to_vec(),
    );
    assert!(verify_emoji_pack(&serde_json::to_vec(&manifest).expect("json"), &extra_files).is_err());
}
