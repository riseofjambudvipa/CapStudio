// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.2 E2E tests — W3C TTML/IMSC 1.1 & MP4 chpl/tx3g Chapter Codec.

use capstudio_interchange::{
    Mp4Chapter, TtmlCue, TtmlDocument, decode_mp4_chpl_box, emit_ttml_imsc11, encode_mp4_chpl_box,
    encode_tx3g_sample_entry, format_ttml_clock_ms, parse_ttml_clock_ms, validate_ttml_imsc11,
};

#[test]
fn mp4_chpl_matches_exact_44_byte_golden_vector() {
    let chapters = vec![
        Mp4Chapter { start_ms: 0, title: "Intro".to_owned() },
        Mp4Chapter { start_ms: 12_500, title: "Main".to_owned() },
    ];
    let bytes = encode_mp4_chpl_box(&chapters).expect("encode chpl");
    let expected: Vec<u8> = vec![
        0x00, 0x00, 0x00, 0x2c, 0x63, 0x68, 0x70, 0x6c, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x49, 0x6e, 0x74, 0x72,
        0x6f, 0x00, 0x00, 0x00, 0x00, 0x07, 0x73, 0x59, 0x40, 0x04, 0x4d, 0x61, 0x69, 0x6e,
    ];
    assert_eq!(bytes, expected);
    let decoded = decode_mp4_chpl_box(&bytes).expect("decode chpl");
    assert_eq!(decoded, chapters);

    let tx3g = encode_tx3g_sample_entry("Inter", 24, 1080, 120).expect("encode tx3g");
    assert_eq!(&tx3g[4..8], b"tx3g");
}

#[test]
fn ttml_imsc11_roundtrip_and_xxe_fail_closed() {
    assert_eq!(format_ttml_clock_ms(3_723_456), "01:02:03.456");
    assert_eq!(parse_ttml_clock_ms("01:02:03.456").expect("parse"), 3_723_456);

    let doc = TtmlDocument {
        language: "en".to_owned(),
        cues: vec![
            TtmlCue {
                begin_ms: 0,
                end_ms: 2_500,
                text: "Hello & <CapStudio>".to_owned(),
                region: "bottom".to_owned(),
            },
            TtmlCue {
                begin_ms: 2_600,
                end_ms: 5_000,
                text: "Broadcast IMSC 1.1".to_owned(),
                region: "bottom".to_owned(),
            },
        ],
    };
    let xml = emit_ttml_imsc11(&doc).expect("emit ttml");
    let report = validate_ttml_imsc11(&xml).expect("validate ttml");
    assert!(report.valid);
    assert_eq!(report.cue_count, 2);

    let xxe = "<!DOCTYPE tt [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><tt></tt>";
    assert!(validate_ttml_imsc11(xxe).is_err());
    assert!(decode_mp4_chpl_box(&[0, 0, 0, 8, b'c', b'h', b'p', b'l']).is_err());
}
