// SPDX-License-Identifier: Apache-2.0

//! E2E tests for CMX 3600 EDL with ASC_SOP/ASC_SAT/M2 and FCPXML 1.14 metadata bridge.

use capstudio_interchange::{
    Cmx3600Edl, EdlAscCdl, EdlEvent, EdlM2Speed, EdlTransition, Timebase,
    edl_to_fcpxml_114_metadata_note, emit_cmx3600_edl, parse_cmx3600_edl,
};

#[test]
fn cmx3600_roundtrip_with_cdl_m2_and_dissolve() {
    let input = "\
TITLE: M22_5_CONFORM
FCM: NON-DROP FRAME

001  A001C001 V     C        01:00:00:00 01:00:05:12 00:00:00:00 00:00:05:12
M2   A001C001 48.0 01:00:00:00
* FROM CLIP NAME: hero_shot_01.mov
* ASC_SOP (1.05 0.98 1.02)(-0.01 0.0 0.02)(1.0 1.04 0.96)
* ASC_SAT 1.12
002  A001C002 V     D    012 02:10:00:00 02:10:04:00 00:00:05:12 00:00:09:12
* FROM CLIP NAME: cutaway_02.mov
* ASC_SAT 0.85
* ASC_SOP (0.95 1.0 1.0)(0.0 0.01 -0.01)(1.0 1.0 1.05)
";

    let parsed = parse_cmx3600_edl(input, Timebase::FPS_24).expect("parse valid EDL");
    assert_eq!(parsed.title, "M22_5_CONFORM");
    assert!(!parsed.drop_frame);
    assert_eq!(parsed.events.len(), 2);

    let ev1 = &parsed.events[0];
    assert_eq!(ev1.event_number, 1);
    assert_eq!(ev1.transition, EdlTransition::Cut);
    assert_eq!(ev1.clip_name.as_deref(), Some("hero_shot_01.mov"));
    assert_eq!(
        ev1.m2_speed,
        Some(EdlM2Speed {
            reel: "A001C001".to_owned(),
            fps: 48.0,
            source_in_tc: "01:00:00:00".to_owned(),
        })
    );
    assert_eq!(
        ev1.asc_cdl,
        Some(EdlAscCdl {
            slope: [1.05, 0.98, 1.02],
            offset: [-0.01, 0.0, 0.02],
            power: [1.0, 1.04, 0.96],
            saturation: Some(1.12),
        })
    );

    let ev2 = &parsed.events[1];
    assert_eq!(
        ev2.transition,
        EdlTransition::Dissolve {
            duration_frames: 12
        }
    );
    assert_eq!(
        ev2.asc_cdl.as_ref().and_then(|c| c.saturation),
        Some(0.85)
    );

    let emitted = emit_cmx3600_edl(&parsed).expect("emit EDL");
    let reparsed = parse_cmx3600_edl(&emitted, Timebase::FPS_24).expect("reparse emitted EDL");
    assert_eq!(reparsed, parsed);
}

#[test]
fn cmx3600_drop_frame_and_fcpxml_114_bridge() {
    let edl = Cmx3600Edl {
        title: "NTSC DF MASTER".to_owned(),
        drop_frame: true,
        timebase: Timebase::FPS_29_97,
        events: vec![EdlEvent {
            event_number: 1,
            reel: "REEL_DF".to_owned(),
            track: "AA/V".to_owned(),
            transition: EdlTransition::Cut,
            src_in: "01:00:00;00".to_owned(),
            src_out: "01:00:10;00".to_owned(),
            rec_in: "00:00:00;00".to_owned(),
            rec_out: "00:00:10;00".to_owned(),
            clip_name: Some("interview & b-roll <1>.mxf".to_owned()),
            asc_cdl: Some(EdlAscCdl {
                slope: [1.1, 1.0, 0.9],
                offset: [0.0, 0.0, 0.0],
                power: [1.0, 1.0, 1.0],
                saturation: Some(1.0),
            }),
            m2_speed: Some(EdlM2Speed {
                reel: "REEL_DF".to_owned(),
                fps: 29.97,
                source_in_tc: "01:00:00;00".to_owned(),
            }),
        }],
    };

    let emitted = emit_cmx3600_edl(&edl).expect("emit DF EDL");
    assert!(emitted.contains("FCM: DROP FRAME"));
    let reparsed = parse_cmx3600_edl(&emitted, Timebase::FPS_29_97).expect("reparse DF EDL");
    assert_eq!(reparsed, edl);

    let xml = edl_to_fcpxml_114_metadata_note(&edl).expect("emit FCPXML 1.14 note");
    assert!(xml.contains(r#"<fcpxml version="1.14">"#));
    assert!(xml.contains("<event name=\"NTSC DF MASTER\">"));
    assert!(xml.contains("<clip "));
    assert!(xml.contains("asc.sop"));
    assert!(xml.contains("asc.sat"));
    assert!(xml.contains("m2.fps"));
    assert!(xml.contains("interview &amp; b-roll &lt;1&gt;.mxf"));
    assert!(xml.contains("1001/30000s"));
}

#[test]
fn cmx3600_rejects_malformed_and_invalid_inputs() {
    // Drop frame on 23.976 must fail.
    let df_23976 = "\
TITLE: BAD_DF
FCM: DROP FRAME
001 REEL V C 01:00:00:00 01:00:05:00 00:00:00:00 00:00:05:00
";
    assert!(parse_cmx3600_edl(df_23976, Timebase::FPS_23_976).is_err());

    // Inverted source timecode range must fail.
    let inverted = "\
TITLE: INVERTED
FCM: NON-DROP FRAME
001 REEL V C 01:00:05:00 01:00:02:00 00:00:00:00 00:00:03:00
";
    assert!(parse_cmx3600_edl(inverted, Timebase::FPS_24).is_err());

    // Malformed timecode must fail.
    let bad_tc = "\
TITLE: BAD_TC
FCM: NON-DROP FRAME
001 REEL V C 01:00:00:99 01:00:05:00 00:00:00:00 00:00:05:00
";
    assert!(parse_cmx3600_edl(bad_tc, Timebase::FPS_24).is_err());

    // Negative slope must fail.
    let neg_slope = "\
TITLE: NEG_SLOPE
FCM: NON-DROP FRAME
001 REEL V C 01:00:00:00 01:00:05:00 00:00:00:00 00:00:05:00
* ASC_SOP (-0.1 1.0 1.0)(0.0 0.0 0.0)(1.0 1.0 1.0)
";
    assert!(parse_cmx3600_edl(neg_slope, Timebase::FPS_24).is_err());

    // Non-positive power must fail.
    let zero_power = "\
TITLE: ZERO_POWER
FCM: NON-DROP FRAME
001 REEL V C 01:00:00:00 01:00:05:00 00:00:00:00 00:00:05:00
* ASC_SOP (1.0 1.0 1.0)(0.0 0.0 0.0)(1.0 0.0 1.0)
";
    assert!(parse_cmx3600_edl(zero_power, Timebase::FPS_24).is_err());

    // NaN/Inf/negative ASC_SAT must fail.
    for bad_sat in ["NaN", "inf", "-0.5"] {
        let edl = format!(
            "TITLE: BAD_SAT\nFCM: NON-DROP FRAME\n001 REEL V C 01:00:00:00 01:00:05:00 00:00:00:00 00:00:05:00\n* ASC_SAT {bad_sat}\n"
        );
        assert!(parse_cmx3600_edl(&edl, Timebase::FPS_24).is_err());
    }

    // Empty event list on emit must fail.
    let empty_edl = Cmx3600Edl {
        title: "EMPTY".to_owned(),
        drop_frame: false,
        timebase: Timebase::FPS_24,
        events: Vec::new(),
    };
    assert!(emit_cmx3600_edl(&empty_edl).is_err());
    assert!(edl_to_fcpxml_114_metadata_note(&empty_edl).is_err());
}
