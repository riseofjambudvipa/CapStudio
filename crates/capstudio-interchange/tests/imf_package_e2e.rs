// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for SMPTE ST 2067 IMF Package validator & XML codec (`M26.5`).

use std::collections::BTreeMap;

use capstudio_interchange::error::InterchangeError;
use capstudio_interchange::imf_package::{
    ImfAssetEntry, ImfAssetMap, ImfCompositionPlaylist, ImfEditRate, ImfHashAlgorithm, ImfMarker,
    ImfPackingList, ImfPklAsset, ImfProbeRequest, ImfResource, ImfSegment, ImfSequence,
    ImfSequenceKind, probe_imf_package_json, validate_imf_package,
};
use capstudio_interchange::imf_xml::{
    MAX_IMF_XML_BYTES, base64_decode, base64_encode, emit_asset_map_xml, emit_cpl_xml,
    emit_pkl_xml, parse_asset_map_xml, parse_cpl_xml, parse_pkl_xml, sha1_digest, sha256_digest,
    validate_imf_relative_path,
};

fn build_sample_imp() -> (
    ImfAssetMap,
    ImfPackingList,
    ImfCompositionPlaylist,
    BTreeMap<String, Vec<u8>>,
) {
    let (v_bytes, a1_bytes) = (b"MXF_VIDEO_23976".to_vec(), b"MXF_AUDIO_EN_51".to_vec());
    let (a2_bytes, s_bytes) = (b"MXF_AUDIO_HI_20".to_vec(), b"<tt>Hello IMF</tt>".to_vec());
    let v_id = "urn:uuid:11111111-1111-4111-8111-111111111111".to_owned();
    let a1_id = "urn:uuid:22222222-2222-4222-8222-222222222222".to_owned();
    let a2_id = "urn:uuid:33333333-3333-4333-8333-333333333333".to_owned();
    let s_id = "urn:uuid:44444444-4444-4444-8444-444444444444".to_owned();
    let pkl_id = "urn:uuid:99999999-9999-4999-8999-999999999999".to_owned();

    let asset = |id: &str, path: &str, pkl: bool, len: Option<usize>| ImfAssetEntry {
        id: id.to_owned(), packing_list: pkl, path: path.to_owned(), offset: 0, length: len.map(|n| n as u64),
    };
    let am = ImfAssetMap {
        id: "urn:uuid:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa".to_owned(),
        creator: "CapStudio 0.1.0".to_owned(),
        volume_count: 1,
        issue_date: "2026-12-24T00:00:00Z".to_owned(),
        issuer: "CapStudio".to_owned(),
        assets: vec![
            asset(&pkl_id, "PKL_main.xml", true, None),
            asset(&v_id, "video/main_image.mxf", false, Some(v_bytes.len())),
            asset(&a1_id, "audio/en_51.mxf", false, Some(a1_bytes.len())),
            asset(&a2_id, "audio/hi_20.mxf", false, Some(a2_bytes.len())),
            asset(&s_id, "subs/en.xml", false, Some(s_bytes.len())),
        ],
    };

    let pkl_asset = |id: &str, alg: ImfHashAlgorithm, data: &[u8], mime: &str| ImfPklAsset {
        id: id.to_owned(),
        annotation: None,
        hash_algorithm: alg,
        hash_base64: match alg {
            ImfHashAlgorithm::Sha1 => base64_encode(&sha1_digest(data)),
            ImfHashAlgorithm::Sha256 => base64_encode(&sha256_digest(data)),
        },
        size: data.len() as u64,
        mime_type: mime.to_owned(),
        original_file_name: None,
    };
    let pkl = ImfPackingList {
        id: pkl_id,
        annotation: Some("Main IMP".to_owned()),
        issue_date: "2026-12-24T00:00:00Z".to_owned(),
        issuer: "CapStudio".to_owned(),
        creator: "CapStudio 0.1.0".to_owned(),
        assets: vec![
            pkl_asset(&v_id, ImfHashAlgorithm::Sha256, &v_bytes, "application/mxf"),
            pkl_asset(&a1_id, ImfHashAlgorithm::Sha1, &a1_bytes, "application/mxf"),
            pkl_asset(&a2_id, ImfHashAlgorithm::Sha256, &a2_bytes, "application/mxf"),
            pkl_asset(&s_id, ImfHashAlgorithm::Sha1, &s_bytes, "application/ttml+xml"),
        ],
    };

    let rate = ImfEditRate { num: 24000, den: 1001 };
    let seq = |id: &str, tid: &str, kind: ImfSequenceKind, tfid: &str| ImfSequence {
        id: id.to_owned(),
        track_id: tid.to_owned(),
        kind,
        resources: vec![ImfResource {
            id: format!("{id}-r"),
            track_file_id: Some(tfid.to_owned()),
            edit_rate: rate,
            intrinsic_duration: 240,
            entry_point: 0,
            source_duration: 240,
            repeat_count: 1,
            source_encoding: None,
        }],
        markers: Vec::new(),
    };
    let make_seg = |idx: u64, marker_offset: u64| ImfSegment {
        id: format!("urn:uuid:00000000-0000-4000-8000-00000000000{idx}"),
        sequences: vec![
            seq(&format!("v-{idx}"), "tr-v", ImfSequenceKind::MainImage, &v_id),
            seq(&format!("a1-{idx}"), "tr-a1", ImfSequenceKind::MainAudio, &a1_id),
            seq(&format!("a2-{idx}"), "tr-a2", ImfSequenceKind::MainAudio, &a2_id),
            seq(&format!("s-{idx}"), "tr-s", ImfSequenceKind::Subtitles, &s_id),
            ImfSequence {
                id: format!("m-{idx}"),
                track_id: "tr-m".to_owned(),
                kind: ImfSequenceKind::Marker,
                resources: Vec::new(),
                markers: vec![ImfMarker { label: "FFOC".to_owned(), offset: marker_offset, annotation: Some("Start".to_owned()) }],
            },
        ],
    };
    let cpl = ImfCompositionPlaylist {
        id: "urn:uuid:cccccccc-cccc-4ccc-8ccc-cccccccccccc".to_owned(),
        annotation: Some("App #2E".to_owned()),
        issue_date: "2026-12-24T00:00:00Z".to_owned(),
        issuer: "CapStudio".to_owned(),
        creator: "CapStudio 0.1.0".to_owned(),
        content_title: "IMF Sample".to_owned(),
        edit_rate: rate,
        segments: vec![make_seg(1, 0), make_seg(2, 120)],
    };
    let payloads = BTreeMap::from([(v_id, v_bytes), (a1_id, a1_bytes), (a2_id, a2_bytes), (s_id, s_bytes)]);
    (am, pkl, cpl, payloads)
}

#[test]
fn lossless_three_doc_roundtrip() {
    assert_eq!(
        sha1_digest(b"abc"),
        [0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78, 0x50, 0xc2, 0x6c, 0x9c, 0xd0, 0xd8, 0x9d]
    );
    assert_eq!(base64_decode(&base64_encode(b"CapStudio IMF")).unwrap(), b"CapStudio IMF");
    let (am, pkl, cpl, payloads) = build_sample_imp();
    let (am_xml, pkl_xml, cpl_xml) = (emit_asset_map_xml(&am).unwrap(), emit_pkl_xml(&pkl).unwrap(), emit_cpl_xml(&cpl).unwrap());
    assert_eq!(parse_asset_map_xml(&am_xml).unwrap(), am);
    assert_eq!(parse_pkl_xml(&pkl_xml).unwrap(), pkl);
    assert_eq!(parse_cpl_xml(&cpl_xml).unwrap(), cpl);
    let report = validate_imf_package(&am, &pkl, &cpl, Some(&payloads));
    assert!(report.valid, "issues: {:?}", report.issues);
    assert!(report.issues.is_empty());
    let req = ImfProbeRequest { asset_map_xml: am_xml, pkl_xml, cpl_xml, payloads_base64: None };
    let out = probe_imf_package_json(&serde_json::to_string(&req).unwrap()).unwrap();
    assert!(out.contains("\"valid\":true"));
}

#[test]
fn cross_doc_integrity_and_tamper_detection() {
    let (am, pkl, cpl, mut payloads) = build_sample_imp();
    let v_id = "urn:uuid:11111111-1111-4111-8111-111111111111".to_owned();
    payloads.get_mut(&v_id).unwrap()[0] ^= 0x01; // 1-bit flip
    let report = validate_imf_package(&am, &pkl, &cpl, Some(&payloads));
    assert!(!report.valid && report.issues.iter().any(|i| i.code == "HashMismatch"));
    payloads.get_mut(&v_id).unwrap().push(0x00); // 1-byte size change
    let report2 = validate_imf_package(&am, &pkl, &cpl, Some(&payloads));
    assert!(report2.issues.iter().any(|i| i.code == "SizeMismatch"));
}

#[test]
fn st2067_3_rational_sync_and_marker_violations() {
    let (am, pkl, mut cpl, _) = build_sample_imp();
    cpl.segments[0].sequences[1].resources[0].source_duration = 239;
    cpl.segments[0].sequences[4].markers[0].offset = 241;
    let report = validate_imf_package(&am, &pkl, &cpl, None);
    assert!(!report.valid);
    assert!(report.issues.iter().any(|i| i.code == "SequenceDurationMismatch"));
    assert!(report.issues.iter().any(|i| i.code == "MarkerOutOfBounds"));
}

#[test]
fn xxe_entity_depth_bomb_and_size_rejection() {
    let xxe = "<!DOCTYPE foo [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><AssetMap/>";
    assert!(matches!(parse_asset_map_xml(xxe), Err(InterchangeError::ImfSecurity(_))));
    assert!(matches!(parse_pkl_xml("<!ENTITY a 'b'><PackingList/>"), Err(InterchangeError::ImfSecurity(_))));
    let mut deep = String::new();
    for i in 0..40 { deep.push_str(&format!("<n{i}>")); }
    for i in (0..40).rev() { deep.push_str(&format!("</n{i}>")); }
    assert!(matches!(parse_cpl_xml(&deep), Err(InterchangeError::ImfSecurity(_))));
    assert!(matches!(parse_asset_map_xml(&"a".repeat(MAX_IMF_XML_BYTES + 1)), Err(InterchangeError::ImfSecurity(_))));
}

#[test]
fn path_traversal_five_vectors_rejected() {
    for v in ["../secret.mxf", "/etc/passwd", "video\\clip.mxf", "C:video/clip.mxf", "video/%2e%2e/secret.mxf"] {
        assert!(matches!(validate_imf_relative_path(v), Err(InterchangeError::ImfSecurity(_))), "vector '{v}'");
    }
    assert!(validate_imf_relative_path("video/reel1/main.mxf").is_ok());
}
