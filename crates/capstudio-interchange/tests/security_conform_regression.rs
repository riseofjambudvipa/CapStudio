// SPDX-License-Identifier: Apache-2.0

use capstudio_interchange::conform_effects::{
    ConformReport, ConformSeverity, import_otio_018_conform,
};
use capstudio_interchange::import_fcpxml_conform;

#[test]
fn conform_report_caps_diagnostics_and_truncates_utf8_context() {
    let mut report = ConformReport::default();
    let long_ctx = "é".repeat(300); // 600 bytes, multi-byte UTF-8
    for i in 0..1_500 {
        report.push(
            ConformSeverity::Warning,
            "TEST_CODE",
            long_ctx.clone(),
            format!("msg {i}"),
        );
    }
    assert_eq!(report.diagnostics.len(), 1_025);
    assert_eq!(
        report.diagnostics.last().map(|d| d.code.as_str()),
        Some("CONFORM_DIAGNOSTICS_TRUNCATED")
    );
    assert!(report.diagnostics[0].context.len() <= 256);
    assert!(report.diagnostics[0].context.is_char_boundary(report.diagnostics[0].context.len()));
}

#[test]
fn otio_conform_rejects_huge_duration_and_handles_out_of_range_audio_lane() {
    let huge_dur = r#"{
        "OTIO_SCHEMA": "Clip.2",
        "name": "OverflowClip",
        "source_range": {
            "OTIO_SCHEMA": "TimeRange.1",
            "duration": { "OTIO_SCHEMA": "RationalTime.1", "value": 1e30, "rate": 24.0 }
        }
    }"#;
    assert!(import_otio_018_conform(huge_dur).is_err());

    let bad_lane = r#"{
        "OTIO_SCHEMA": "Clip.2",
        "name": "LaneOverflowClip",
        "source_range": {
            "OTIO_SCHEMA": "TimeRange.1",
            "duration": { "OTIO_SCHEMA": "RationalTime.1", "value": 48.0, "rate": 24.0 }
        },
        "metadata": {
            "capstudio": {
                "audio_role": "dialogue",
                "audio_lane": 999999999999
            }
        }
    }"#;
    let (clip, report) = import_otio_018_conform(bad_lane).expect("valid clip with bad lane should warn");
    assert!(clip.audio_role.is_none());
    assert!(report
        .diagnostics
        .iter()
        .any(|d| d.code == "OTIO_AUDIO_LANE_OUT_OF_RANGE"));
}

#[test]
fn fcpxml_conform_rejects_mixed_case_doctype_and_excessive_timemap_points() {
    let doctype_xml = r#"<!dOcTyPe fcpxml><fcpxml version="1.11"><clip name="a" duration="60f" fps="30"/></fcpxml>"#;
    assert!(import_fcpxml_conform(doctype_xml).is_err());

    let mut huge_tm = String::from(
        r#"<fcpxml version="1.11"><clip name="a" duration="60f" fps="30"><timeMap>"#,
    );
    for i in 0..4_100 {
        huge_tm.push_str(&format!(r#"<timept time="{i}/24s" value="{i}/24s" interp="linear"/>"#));
    }
    huge_tm.push_str("</timeMap></clip></fcpxml>");
    assert!(import_fcpxml_conform(&huge_tm).is_err());

    let valid_xml = r#"<fcpxml version="1.11"><clip name="clean" duration="60f" fps="30"></clip></fcpxml>"#;
    let (clip, report) = import_fcpxml_conform(valid_xml).expect("valid FCPXML should parse");
    assert_eq!(clip.name, "clean");
    assert!(report.is_lossless());
}
