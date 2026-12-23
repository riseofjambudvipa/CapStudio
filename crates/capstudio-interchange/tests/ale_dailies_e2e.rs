// SPDX-License-Identifier: Apache-2.0

//! Real E2E tests for M25.5 Avid Log Exchange (ALE) Dailies Metadata & ASC CDL Codec.

use capstudio_interchange::{
    AleDailiesReport, AleDailiesRequest, InterchangeError, MAX_ALE_COLUMNS, Timebase,
    capstudio_ale_dailies_json, emit_ale, format_asc_sop, inspect_ale, parse_ale, parse_asc_sat,
    parse_asc_sop,
};

fn sample_dailies_ale_crlf_bom() -> String {
    let lf = "\u{FEFF}Heading\n\
FIELD_DELIM\tTABS\n\
VIDEO_FORMAT\t1080\n\
AUDIO_FORMAT\t48khz\n\
FPS\t23.976\n\
TAPE\tA001C001\n\
PROJECT\tCapStudioFeature\n\
\n\
Column\n\
Name\tTracks\tStart\tEnd\tTape\tScene\tTake\tShoot Date\tSound Roll\tUNC\tASC_SOP\tASC_SAT\tCamera Roll\tLUT\tColorist Note\n\
\n\
Data\n\
A001C001_261223_R1AB\tVA1A2A3A4\t01:00:00:00\t01:00:10:12\tA001\t14A\t3\t2026-12-23\tSR04\t/mnt/dailies/A001/A001C001.mxf\t((1.050000 0.980000 1.020000)(-0.015000 0.002500 0.010000)(1.010000 0.995000 1.030000))\t1.125000\tA001\tARRI_LogC4_Rec709\tHero close-up\n\
A001C002_261223_R1AB\tVA1A2\t01:05:00:00\t01:05:05:00\t\t14A\t4\t2026-12-23\tSR04\t/mnt/dailies/A001/A001C002.mxf\t\t\tA001\tARRI_LogC4_Rec709\tMOS insert\n";
    lf.replace('\n', "\r\n")
}

#[test]
fn ale_bom_crlf_lossless_roundtrip_and_cdl_precision() {
    let raw = sample_dailies_ale_crlf_bom();
    let doc1 = parse_ale(&raw).expect("valid BOM+CRLF dailies ALE must parse");

    assert_eq!(doc1.heading.field_delim, "TABS");
    assert_eq!(doc1.heading.video_format.as_deref(), Some("1080"));
    assert_eq!(doc1.heading.audio_format.as_deref(), Some("48khz"));
    assert_eq!(doc1.heading.fps_raw, "23.976");
    assert_eq!(doc1.heading.timebase, Timebase::FPS_23_976);
    assert_eq!(doc1.heading.tape.as_deref(), Some("A001C001"));
    assert_eq!(
        doc1.heading.extra_headers,
        vec![("PROJECT".to_owned(), "CapStudioFeature".to_owned())]
    );
    assert_eq!(doc1.columns.len(), 15);
    assert_eq!(doc1.rows.len(), 2);

    // Row 0: full dailies + ASC CDL + custom columns.
    let r0 = &doc1.rows[0];
    assert_eq!(r0.name, "A001C001_261223_R1AB");
    assert_eq!(r0.tracks.as_deref(), Some("VA1A2A3A4"));
    assert_eq!(r0.start.to_string(), "01:00:00:00");
    assert_eq!(r0.end.to_string(), "01:00:10:12");
    assert_eq!(r0.duration_frames, 10 * 24 + 12);
    assert_eq!(r0.tape.as_deref(), Some("A001"));
    assert_eq!(r0.scene.as_deref(), Some("14A"));
    assert_eq!(r0.take.as_deref(), Some("3"));
    assert_eq!(r0.shoot_date.as_deref(), Some("2026-12-23"));
    assert_eq!(r0.sound_roll.as_deref(), Some("SR04"));
    assert_eq!(r0.unc.as_deref(), Some("/mnt/dailies/A001/A001C001.mxf"));
    assert_eq!(doc1.column_value(0, "LUT"), Some("ARRI_LogC4_Rec709"));
    assert_eq!(doc1.column_value(0, "Colorist Note"), Some("Hero close-up"));

    let cdl0 = r0.cdl.expect("row 0 must carry ASC CDL");
    assert!((cdl0.slope[0] - 1.05).abs() <= 1e-6);
    assert!((cdl0.slope[1] - 0.98).abs() <= 1e-6);
    assert!((cdl0.slope[2] - 1.02).abs() <= 1e-6);
    assert!((cdl0.offset[0] - (-0.015)).abs() <= 1e-6);
    assert!((cdl0.offset[1] - 0.0025).abs() <= 1e-6);
    assert!((cdl0.offset[2] - 0.01).abs() <= 1e-6);
    assert!((cdl0.power[0] - 1.01).abs() <= 1e-6);
    assert!((cdl0.power[1] - 0.995).abs() <= 1e-6);
    assert!((cdl0.power[2] - 1.03).abs() <= 1e-6);
    assert!((cdl0.saturation.unwrap() - 1.125).abs() <= 1e-6);

    // Row 1 inherits global heading TAPE when cell is empty, and has no CDL.
    let r1 = &doc1.rows[1];
    assert_eq!(r1.tape.as_deref(), Some("A001C001"));
    assert_eq!(r1.duration_frames, 5 * 24);
    assert!(r1.cdl.is_none());

    // Emit -> re-parse lossless roundtrip.
    let emitted = emit_ale(&doc1).expect("emit_ale must succeed");
    let doc2 = parse_ale(&emitted).expect("re-parsed ALE must succeed");
    assert_eq!(doc1.heading, doc2.heading);
    assert_eq!(doc1.columns, doc2.columns);
    assert_eq!(doc1.rows.len(), doc2.rows.len());
    for (a, b) in doc1.rows.iter().zip(doc2.rows.iter()) {
        assert_eq!(a.name, b.name);
        assert_eq!(a.start, b.start);
        assert_eq!(a.end, b.end);
        assert_eq!(a.duration_frames, b.duration_frames);
        assert_eq!(a.cells, b.cells);
        match (a.cdl, b.cdl) {
            (Some(ca), Some(cb)) => {
                for i in 0..3 {
                    assert!((ca.slope[i] - cb.slope[i]).abs() <= 1e-6);
                    assert!((ca.offset[i] - cb.offset[i]).abs() <= 1e-6);
                    assert!((ca.power[i] - cb.power[i]).abs() <= 1e-6);
                }
                assert!((ca.saturation.unwrap() - cb.saturation.unwrap()).abs() <= 1e-6);
            }
            (None, None) => {}
            _ => panic!("CDL presence mismatch across roundtrip"),
        }
    }
}

#[test]
fn ale_drop_frame_2997_and_5994_timecode_validation() {
    let ale_2997_df = "Heading\n\
FIELD_DELIM\tTABS\n\
FPS\t29.97\n\
\n\
Column\n\
Name\tStart\tEnd\n\
\n\
Data\n\
DF_CLIP\t01:00:59;28\t01:01:00;04\n";
    let doc = parse_ale(ale_2997_df).expect("valid 29.97 DF ALE must parse");
    assert_eq!(doc.heading.timebase, Timebase::FPS_29_97);
    assert!(doc.rows[0].start.drop_frame);
    // 01:00:59;28 -> ;29 -> (drops ;00, ;01) -> 01:01:00;02 -> ;03 -> ;04 => 4 frames.
    assert_eq!(doc.rows[0].duration_frames, 4);

    // Dropped frame label 01:01:00;00 at 29.97 DF must fail closed.
    let bad_df = ale_2997_df.replace("01:01:00;04", "01:01:00;00");
    let err = parse_ale(&bad_df).expect_err("dropped frame number must fail closed");
    assert!(matches!(err, InterchangeError::DroppedFrameNumber { .. }));

    // Drop-frame semicolon on 23.976 must fail closed per SMPTE ST 12-1.
    let bad_23976_df = ale_2997_df.replace("29.97", "23.976");
    let err = parse_ale(&bad_23976_df).expect_err("DF on 23.976 must fail closed");
    assert!(matches!(err, InterchangeError::UnsupportedDropFrame { .. }));

    // Mixed DF / NDF on the same row must fail closed.
    let mixed = ale_2997_df.replace("01:01:00;04", "01:01:00:04");
    assert!(parse_ale(&mixed).is_err());

    // End before Start must fail closed.
    let reversed = "Heading\nFIELD_DELIM\tTABS\nFPS\t24\n\nColumn\nName\tStart\tEnd\n\nData\nREV\t01:00:10:00\t01:00:05:00\n";
    assert!(parse_ale(reversed).is_err());
}

#[test]
fn ale_json_probe_and_roundtrip_bridge() {
    let req = AleDailiesRequest {
        ale_text: sample_dailies_ale_crlf_bom(),
        emit_roundtrip: true,
    };
    let req_json = serde_json::to_string(&req).expect("serialize request");
    let resp_json = capstudio_ale_dailies_json(&req_json).expect("JSON bridge must succeed");
    let report: AleDailiesReport = serde_json::from_str(&resp_json).expect("deserialize report");

    assert_eq!(report.row_count, 2);
    assert_eq!(report.column_count, 15);
    assert_eq!(report.cdl_row_count, 1);
    assert_eq!(report.total_duration_frames, (10 * 24 + 12) + (5 * 24));
    let emitted = report.emitted_ale.as_deref().expect("emitted ALE present");

    // Re-inspecting emitted ALE yields identical counts and frames.
    let report2 = inspect_ale(&AleDailiesRequest {
        ale_text: emitted.to_owned(),
        emit_roundtrip: false,
    })
    .expect("re-inspect emitted ALE");
    assert_eq!(report2.row_count, report.row_count);
    assert_eq!(report2.total_duration_frames, report.total_duration_frames);
    assert_eq!(report2.cdl_row_count, report.cdl_row_count);
    assert!(report2.emitted_ale.is_none());
}

#[test]
fn ale_fail_closed_security_and_structural_validation() {
    // Missing FIELD_DELIM.
    assert!(parse_ale("Heading\nFPS\t24\nColumn\nName\tStart\tEnd\nData\nC1\t00:00:00:00\t00:00:01:00\n").is_err());

    // Unsupported FIELD_DELIM (CSV instead of TABS).
    assert!(parse_ale("Heading\nFIELD_DELIM\tCOMMAS\nFPS\t24\nColumn\nName\tStart\tEnd\nData\nC1\t00:00:00:00\t00:00:01:00\n").is_err());

    // Missing Data section.
    assert!(parse_ale("Heading\nFIELD_DELIM\tTABS\nFPS\t24\nColumn\nName\tStart\tEnd\n").is_err());

    // Duplicate column names (case-insensitive).
    assert!(parse_ale("Heading\nFIELD_DELIM\tTABS\nFPS\t24\nColumn\nName\tname\tStart\tEnd\nData\nC1\tC2\t00:00:00:00\t00:00:01:00\n").is_err());

    // Row width mismatch.
    assert!(parse_ale("Heading\nFIELD_DELIM\tTABS\nFPS\t24\nColumn\nName\tStart\tEnd\nData\nC1\t00:00:00:00\n").is_err());

    // Path traversal in UNC must fail closed.
    let traversal = "Heading\nFIELD_DELIM\tTABS\nFPS\t24\nColumn\nName\tStart\tEnd\tUNC\nData\nC1\t00:00:00:00\t00:00:01:00\t/mnt/dailies/../../etc/passwd\n";
    assert!(parse_ale(traversal).is_err());

    // Windows-style path traversal in UNC must also fail closed.
    let win_traversal = "Heading\nFIELD_DELIM\tTABS\nFPS\t24\nColumn\nName\tStart\tEnd\tUNC\nData\nC1\t00:00:00:00\t00:00:01:00\t\\\\server\\share\\..\\secret.mxf\n";
    assert!(parse_ale(win_traversal).is_err());

    // Control character (NUL / BEL) in cell must fail closed.
    let ctrl_char = "Heading\nFIELD_DELIM\tTABS\nFPS\t24\nColumn\nName\tStart\tEnd\nData\nC1\x07\t00:00:00:00\t00:00:01:00\n";
    assert!(parse_ale(ctrl_char).is_err());

    // Column count exceeding MAX_ALE_COLUMNS must fail closed.
    let too_many_cols: Vec<String> = (0..=MAX_ALE_COLUMNS).map(|i| format!("Col{i}")).collect();
    let header_overflow = format!(
        "Heading\nFIELD_DELIM\tTABS\nFPS\t24\nColumn\n{}\nData\n",
        too_many_cols.join("\t")
    );
    assert!(parse_ale(&header_overflow).is_err());
}

#[test]
fn asc_cdl_parser_formatter_and_fail_closed_bounds() {
    let formatted = format_asc_sop([1.2, 1.0, 0.9], [-0.02, 0.0, 0.03], [1.05, 1.0, 0.95]);
    let (s, o, p) = parse_asc_sop(&formatted).expect("formatted SOP must parse");
    assert!((s[0] - 1.2).abs() <= 1e-6);
    assert!((o[0] - (-0.02)).abs() <= 1e-6);
    assert!((p[2] - 0.95).abs() <= 1e-6);
    assert!((parse_asc_sat("0.85").unwrap() - 0.85).abs() <= 1e-6);

    // Negative slope, non-positive power, NaN/Inf, negative saturation must fail closed.
    assert!(parse_asc_sop("((-0.1 1.0 1.0)(0 0 0)(1 1 1))").is_err());
    assert!(parse_asc_sop("((1 1 1)(0 0 0)(0.0 1 1))").is_err());
    assert!(parse_asc_sop("((1 1 1)(0 0 0)(-1.0 1 1))").is_err());
    assert!(parse_asc_sop("((NaN 1 1)(0 0 0)(1 1 1))").is_err());
    assert!(parse_asc_sop("((inf 1 1)(0 0 0)(1 1 1))").is_err());
    assert!(parse_asc_sat("-0.01").is_err());
    assert!(parse_asc_sat("NaN").is_err());
}
