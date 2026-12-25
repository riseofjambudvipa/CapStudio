// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for ITU-R BS.2076 ADM BWF (`axml` + `chna`) spatial audio metadata.

use capstudio_interchange::{
    AdmAudioId, AdmChnaChunk, AdmPolarPosition, AdmPosition, CHNA_AUDIO_ID_BYTES,
    CHNA_HEADER_BYTES, MAX_ADM_XML_DEPTH, MAX_CHNA_UIDS, decode_axml, decode_chna,
    embed_adm_in_wav_bytes, encode_axml, encode_chna, extract_adm_from_wav_bytes,
    preset_atmos_7_1_4_with_object, preset_direct_speakers_5_1, preset_hoa_ambix, validate_adm,
};

fn minimal_pcm_wav(sample_frames: usize, channels: u16) -> Vec<u8> {
    let sample_rate: u32 = 48_000;
    let bits_per_sample: u16 = 16;
    let block_align = channels * (bits_per_sample / 8);
    let byte_rate = sample_rate * u32::from(block_align);
    let data_len = (sample_frames * usize::from(block_align)) as u32;

    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.resize(44 + data_len as usize, 0);
    out
}

#[test]
fn presets_validate_cleanly() {
    let p51 = preset_direct_speakers_5_1();
    let r51 = validate_adm(&p51);
    assert!(r51.valid, "5.1 preset issues: {:?}", r51.issues);
    assert_eq!(r51.programme_count, 1);
    assert_eq!(r51.object_count, 1);
    assert_eq!(r51.track_uid_count, 6);
    assert_eq!(r51.chna_uid_count, 6);

    let p714 = preset_atmos_7_1_4_with_object();
    let r714 = validate_adm(&p714);
    assert!(r714.valid, "7.1.4+Obj preset issues: {:?}", r714.issues);
    assert_eq!(r714.object_count, 2);
    assert_eq!(r714.track_uid_count, 13);
    assert_eq!(r714.chna_uid_count, 13);

    let phoa = preset_hoa_ambix();
    let rhoa = validate_adm(&phoa);
    assert!(rhoa.valid, "HOA AmbiX preset issues: {:?}", rhoa.issues);
    assert_eq!(rhoa.track_uid_count, 4);
    assert_eq!(rhoa.chna_uid_count, 4);
}

#[test]
fn chna_binary_exact_byte_roundtrip() {
    let chunk = AdmChnaChunk {
        num_tracks: 2,
        num_uids: 2,
        audio_ids: vec![
            AdmAudioId {
                track_index: 1,
                uid: "ATU_00000001".to_string(),
                track_ref: "AT_00010001_01".to_string(),
                pack_ref: "AP_00010001".to_string(),
            },
            AdmAudioId {
                track_index: 2,
                uid: "ATU_00000002".to_string(),
                track_ref: "AT_00010002_01".to_string(),
                pack_ref: "AP_00010001".to_string(),
            },
        ],
    };

    let bytes = encode_chna(&chunk).expect("encode_chna should succeed");
    assert_eq!(bytes.len(), CHNA_HEADER_BYTES + 2 * CHNA_AUDIO_ID_BYTES);
    assert_eq!(&bytes[0..2], &2u16.to_le_bytes());
    assert_eq!(&bytes[2..4], &2u16.to_le_bytes());
    assert_eq!(&bytes[4..6], &1u16.to_le_bytes());
    assert_eq!(&bytes[6..18], b"ATU_00000001");
    assert_eq!(&bytes[18..32], b"AT_00010001_01");
    assert_eq!(&bytes[32..43], b"AP_00010001");
    assert_eq!(bytes[43], 0x00);

    let decoded = decode_chna(&bytes).expect("decode_chna should succeed");
    assert_eq!(decoded, chunk);
}

#[test]
fn chna_rejects_malformed_inputs() {
    assert!(decode_chna(&[0, 1]).is_err(), "truncated header must fail");
    assert!(
        decode_chna(&[1, 0, 1, 0, 0, 0]).is_err(),
        "truncated record must fail"
    );

    let mut bad_count = vec![0u8; 4];
    let over = (MAX_CHNA_UIDS as u16) + 1;
    bad_count[2..4].copy_from_slice(&over.to_le_bytes());
    assert!(decode_chna(&bad_count).is_err(), "num_uids > MAX must fail");

    let zero_track = AdmChnaChunk {
        num_tracks: 1,
        num_uids: 1,
        audio_ids: vec![AdmAudioId {
            track_index: 0,
            uid: "ATU_00000001".to_string(),
            track_ref: "AT_00010001_01".to_string(),
            pack_ref: "AP_00010001".to_string(),
        }],
    };
    assert!(encode_chna(&zero_track).is_err(), "track_index=0 must fail");
}

#[test]
fn axml_xml_roundtrip() {
    let orig = preset_atmos_7_1_4_with_object();
    let xml = encode_axml(&orig).expect("encode_axml should succeed");
    let mut parsed = decode_axml(&xml).expect("decode_axml should succeed");
    parsed.chna = orig.chna.clone();
    assert_eq!(parsed, orig);
    assert!(validate_adm(&parsed).valid);
}

#[test]
fn riff_wav_embed_and_extract_roundtrip_and_replace() {
    let wav = minimal_pcm_wav(16, 6);
    let mut doc = preset_direct_speakers_5_1();
    // Ensure odd-length axml exercises RIFF zero-pad handling.
    if encode_axml(&doc).expect("encode").len().is_multiple_of(2) {
        doc.programmes[0].name.push('!');
    }
    let axml_len = encode_axml(&doc).expect("encode").len();
    assert_eq!(axml_len % 2, 1, "test expects odd-length axml payload");

    let embedded = embed_adm_in_wav_bytes(&wav, &doc).expect("embed should succeed");
    let riff_size = u32::from_le_bytes([embedded[4], embedded[5], embedded[6], embedded[7]]);
    assert_eq!(riff_size as usize, embedded.len() - 8);

    let extracted = extract_adm_from_wav_bytes(&embedded).expect("extract should succeed");
    assert_eq!(extracted, doc);
    assert!(validate_adm(&extracted).valid);

    // Re-embedding should replace prior axml/chna chunks cleanly.
    let doc2 = preset_hoa_ambix();
    let replaced = embed_adm_in_wav_bytes(&embedded, &doc2).expect("replace should succeed");
    let extracted2 = extract_adm_from_wav_bytes(&replaced).expect("extract replaced");
    assert_eq!(extracted2, doc2);
    assert!(validate_adm(&extracted2).valid);
}

#[test]
fn validate_adm_detects_referential_and_bounds_errors() {
    let mut doc = preset_direct_speakers_5_1();
    doc.objects[0].track_uid_refs.push("ATU_99999999".to_string());
    doc.objects[0].pack_format_refs.push("AP_99999999".to_string());
    doc.channel_formats[0].blocks[0].position = AdmPosition::Polar(AdmPolarPosition {
        azimuth: 225.0,
        elevation: 0.0,
        distance: 1.0,
    });
    let report = validate_adm(&doc);
    assert!(!report.valid);
    let codes: Vec<&str> = report.issues.iter().map(|i| i.code.as_str()).collect();
    assert!(codes.contains(&"BROKEN_TRACK_UID_REF"));
    assert!(codes.contains(&"BROKEN_PACK_REF"));
    assert!(codes.contains(&"POLAR_OUT_OF_RANGE"));
}

#[test]
fn decode_axml_rejects_xxe_nul_and_excessive_depth() {
    let doctype = r#"<?xml version="1.0"?><!DOCTYPE foo [<!ENTITY xxe "boom">]><ebuCoreMain/>"#;
    assert!(decode_axml(doctype).is_err(), "DOCTYPE/ENTITY must fail");

    let nul = "<ebuCoreMain>\0</ebuCoreMain>";
    assert!(decode_axml(nul).is_err(), "NUL byte must fail");

    let mut deep = String::new();
    for i in 0..=(MAX_ADM_XML_DEPTH + 1) {
        deep.push_str(&format!("<n{i}>"));
    }
    for i in (0..=(MAX_ADM_XML_DEPTH + 1)).rev() {
        deep.push_str(&format!("</n{i}>"));
    }
    assert!(decode_axml(&deep).is_err(), "depth > MAX must fail");
}
