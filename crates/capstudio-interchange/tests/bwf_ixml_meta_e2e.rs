// SPDX-License-Identifier: Apache-2.0

//! E2E verification for M24.5 Broadcast Wave `bext` v2 + `iXML` metadata codec.

use capstudio_interchange::bwf_ixml_meta::{
    BEXT_V2_FIXED_BYTES, BextV2Metadata, IxmlMetadata, IxmlTrack, decode_bext_v2,
    emit_bwf_wav_bytes, encode_bext_v2, parse_bwf_wav_bytes,
};

#[test]
fn bwf_bext_v2_and_ixml_roundtrip_is_lossless() {
    let time_ref: u64 = (1_u64 << 33) + 172_800_000; // Tests full 64-bit TimeReferenceHigh + Low.
    let bext = BextV2Metadata {
        description: "Scene 14A Take 3 — Boom + Dual Lav".to_string(),
        originator: "CapStudio Sound Recorder".to_string(),
        originator_reference: "USCAP202612230001".to_string(),
        origination_date: "2026-12-23".to_string(),
        origination_time: "08:15:42".to_string(),
        time_reference: time_ref,
        version: 2,
        umid_hex: "060a2b340101010501010d4313000000".to_string() + &"00".repeat(48),
        loudness_value: -2300,
        loudness_range: 650,
        max_true_peak_level: -120,
        max_momentary_loudness: -1850,
        max_short_term_loudness: -2010,
        coding_history: "A=PCM,F=48000,W=24,M=multi,T=CapStudio\r\n".to_string(),
    };
    let ixml = IxmlMetadata {
        project: "Neon Horizon".to_string(),
        scene: "14A".to_string(),
        take: "3".to_string(),
        tape: "SND004".to_string(),
        note: "Clean dialogue; airplane at tail".to_string(),
        timecode_rate: "24000/1001".to_string(),
        timecode_flag: "NDF".to_string(),
        tracks: vec![
            IxmlTrack {
                channel_index: 1,
                interleave_index: 1,
                name: "Boom 1".to_string(),
                function: "Boom".to_string(),
            },
            IxmlTrack {
                channel_index: 2,
                interleave_index: 2,
                name: "Lav Maya".to_string(),
                function: "Dialogue".to_string(),
            },
        ],
    };

    // Odd-length PCM payload (5 bytes) explicitly tests RIFF even-byte pad handling.
    let wav = emit_bwf_wav_bytes(Some(&bext), Some(&ixml), 48_000, 2, &[1, 2, 3, 4, 5])
        .expect("emit BWF WAV");
    let parsed = parse_bwf_wav_bytes(&wav).expect("parse BWF WAV");

    assert_eq!(parsed.bext.as_ref(), Some(&bext));
    assert_eq!(parsed.ixml.as_ref(), Some(&ixml));
    assert_eq!(parsed.chunk_ids, vec!["fmt ", "bext", "iXML", "data"]);
    assert_eq!(parsed.total_bytes, wav.len());
}

#[test]
fn bext_binary_layout_matches_ebu_tech_3285_v2_offsets() {
    let bext = BextV2Metadata {
        time_reference: 0x0000_0002_1234_5678,
        version: 2,
        loudness_value: -2400,
        ..BextV2Metadata::default()
    };
    let raw = encode_bext_v2(&bext).expect("encode bext");
    assert_eq!(raw.len(), BEXT_V2_FIXED_BYTES);
    assert_eq!(
        u32::from_le_bytes([raw[338], raw[339], raw[340], raw[341]]),
        0x1234_5678
    );
    assert_eq!(
        u32::from_le_bytes([raw[342], raw[343], raw[344], raw[345]]),
        0x0000_0002
    );
    assert_eq!(u16::from_le_bytes([raw[346], raw[347]]), 2);
    assert_eq!(i16::from_le_bytes([raw[412], raw[413]]), -2400);

    let decoded = decode_bext_v2(&raw).expect("decode bext");
    assert_eq!(decoded.time_reference, 0x0000_0002_1234_5678);
    assert_eq!(decoded.loudness_value, -2400);
}

#[test]
fn fail_closed_on_truncated_corrupt_or_overflowing_chunks() {
    // Too short header.
    assert!(parse_bwf_wav_bytes(b"RIFF\x00\x00").is_err());
    // Wrong magic.
    assert!(parse_bwf_wav_bytes(b"NOTR\x04\x00\x00\x00WAVE").is_err());
    // Truncated RIFF size (claims 1000 bytes, only 12 present).
    let mut trunc_riff = b"RIFF".to_vec();
    trunc_riff.extend_from_slice(&1000u32.to_le_bytes());
    trunc_riff.extend_from_slice(b"WAVE");
    assert!(parse_bwf_wav_bytes(&trunc_riff).is_err());

    // Oversized chunk inside RIFF.
    let mut bad_chunk = b"RIFF".to_vec();
    bad_chunk.extend_from_slice(&16u32.to_le_bytes()); // total 24 bytes
    bad_chunk.extend_from_slice(b"WAVE");
    bad_chunk.extend_from_slice(b"bext");
    bad_chunk.extend_from_slice(&9999u32.to_le_bytes());
    bad_chunk.extend_from_slice(&[0u8; 4]);
    assert!(parse_bwf_wav_bytes(&bad_chunk).is_err());

    // Too small bext chunk (< 602 bytes).
    assert!(decode_bext_v2(&vec![0u8; 601]).is_err());

    // Malformed iXML inside valid RIFF.
    let mut bad_ixml = b"RIFF".to_vec();
    let payload = b"<NOT_BWFXML><UNCLOSED>";
    let riff_sz = (4 + 8 + payload.len()) as u32;
    bad_ixml.extend_from_slice(&riff_sz.to_le_bytes());
    bad_ixml.extend_from_slice(b"WAVE");
    bad_ixml.extend_from_slice(b"iXML");
    bad_ixml.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bad_ixml.extend_from_slice(payload);
    assert!(parse_bwf_wav_bytes(&bad_ixml).is_err());
}
