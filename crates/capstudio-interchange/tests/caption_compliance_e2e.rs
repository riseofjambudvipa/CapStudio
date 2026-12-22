// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M23.5 broadcast caption compliance validator & auto-fixer.

use capstudio_interchange::{
    BIDI_FSI, BIDI_PDI, CaptionComplianceReport, CaptionComplianceRequest, CaptionCue,
    CaptionStandard, ViolationSeverity, capstudio_caption_compliance_json, isolate_arabic_bidi,
    segment_grapheme_clusters, validate_and_fix_captions, wrap_lines_grapheme_safe,
};

#[test]
fn cea608_wraps_at_32_chars() {
    let req = CaptionComplianceRequest {
        standard: CaptionStandard::Cea608,
        fps: 29.97,
        cues: vec![CaptionCue {
            index: 0,
            start_ms: 0.0,
            end_ms: 4000.0,
            text: "This is a broadcast caption line exceeding thirty two chars".to_owned(),
        }],
        shot_changes_ms: vec![],
        cps_latin_override: None,
        cps_cjk_indic_override: None,
        auto_fix: true,
    };

    let report = validate_and_fix_captions(&req).expect("valid CEA-608 request");
    assert!(!report.compliant);
    assert!(report.violations.iter().any(|v| v.rule_code == "MAX_LINE_CHARS_EXCEEDED"));
    let fixed_lines: Vec<&str> = report.fixed_cues[0].text.split('\n').collect();
    assert!(fixed_lines.len() >= 2);
    for line in fixed_lines {
        assert!(line.chars().count() <= 32, "line exceeded 32 chars: {line}");
    }
}

#[test]
fn cea708_allows_42_chars_and_flags_overflow() {
    let ok_req = CaptionComplianceRequest {
        standard: CaptionStandard::Cea708,
        fps: 24.0,
        cues: vec![CaptionCue {
            index: 1,
            start_ms: 100.0,
            end_ms: 3000.0,
            text: "Exactly forty two characters in this line!".to_owned(),
        }],
        shot_changes_ms: vec![],
        cps_latin_override: None,
        cps_cjk_indic_override: None,
        auto_fix: false,
    };
    let ok_report = validate_and_fix_captions(&ok_req).expect("valid CEA-708");
    assert!(ok_report.compliant);
    assert_eq!(ok_report.error_count, 0);

    let bad_req = CaptionComplianceRequest {
        cues: vec![CaptionCue {
            index: 2,
            start_ms: 100.0,
            end_ms: 3000.0,
            text: "This line definitely exceeds the forty two character CEA-708 limit here".to_owned(),
        }],
        ..ok_req
    };
    let bad_report = validate_and_fix_captions(&bad_req).expect("valid CEA-708 overflow");
    assert!(!bad_report.compliant);
    assert!(bad_report.violations.iter().any(|v| v.rule_code == "MAX_LINE_CHARS_EXCEEDED"));
}

#[test]
fn ebu_ttd_checks_cps_15_to_17() {
    let fast_req = CaptionComplianceRequest {
        standard: CaptionStandard::EbuTtD,
        fps: 25.0,
        cues: vec![CaptionCue {
            index: 0,
            start_ms: 0.0,
            end_ms: 1000.0,
            text: "Way too many characters here".to_owned(), // 28 CPS > 17
        }],
        shot_changes_ms: vec![],
        cps_latin_override: None,
        cps_cjk_indic_override: None,
        auto_fix: true,
    };
    let fast_report = validate_and_fix_captions(&fast_req).expect("valid EBU-TT-D");
    assert!(!fast_report.compliant);
    assert!(fast_report.violations.iter().any(|v| v.rule_code == "EBU_TTD_CPS_EXCEEDED"));

    let slow_req = CaptionComplianceRequest {
        cues: vec![CaptionCue {
            index: 0,
            start_ms: 0.0,
            end_ms: 4000.0,
            text: "Short text".to_owned(), // 2.5 CPS < 15
        }],
        ..fast_req
    };
    let slow_report = validate_and_fix_captions(&slow_req).expect("valid slow EBU-TT-D");
    assert!(slow_report.compliant);
    assert!(
        slow_report
            .violations
            .iter()
            .any(|v| v.rule_code == "EBU_TTD_CPS_BELOW_TARGET" && v.severity == ViolationSeverity::Info)
    );
}

#[test]
fn netflix_min_dur_min_gap_gap_closure_and_shot_snap_at_24fps() {
    let frame_ms = 1000.0 / 24.0;
    let req = CaptionComplianceRequest {
        standard: CaptionStandard::NetflixTimedText,
        fps: 24.0,
        cues: vec![
            // Too short: 10 frames (< 20f min)
            CaptionCue {
                index: 0,
                start_ms: 0.0,
                end_ms: 10.0 * frame_ms,
                text: "Hello".to_owned(),
            },
            // Gap of 1 frame (< 2f min) before cue 2
            CaptionCue {
                index: 1,
                start_ms: 1000.0,
                end_ms: 2000.0,
                text: "World line".to_owned(),
            },
            CaptionCue {
                index: 2,
                start_ms: 2000.0 + 1.0 * frame_ms,
                end_ms: 3000.0,
                text: "Next cue".to_owned(),
            },
            // Gap of 6 frames (in 3-11f closure window) before cue 4
            CaptionCue {
                index: 3,
                start_ms: 3000.0 + 6.0 * frame_ms,
                end_ms: 4000.0,
                text: "After gap".to_owned(),
            },
            // Near shot change at 5200 ms (start within 0.5 s)
            CaptionCue {
                index: 4,
                start_ms: 5000.0,
                end_ms: 6500.0,
                text: "Shot snap".to_owned(),
            },
        ],
        shot_changes_ms: vec![5200.0],
        cps_latin_override: None,
        cps_cjk_indic_override: None,
        auto_fix: true,
    };

    let report = validate_and_fix_captions(&req).expect("valid Netflix request");
    assert!(report.violations.iter().any(|v| v.rule_code == "NETFLIX_MIN_DURATION"));
    assert!(report.violations.iter().any(|v| v.rule_code == "NETFLIX_MIN_GAP"));
    assert!(report.violations.iter().any(|v| v.rule_code == "NETFLIX_GAP_CLOSURE"));
    assert!(report.violations.iter().any(|v| v.rule_code == "NETFLIX_SHOT_SNAP_START"));

    // Verify auto-fixes
    let dur0 = report.fixed_cues[0].end_ms - report.fixed_cues[0].start_ms;
    assert!(dur0 >= 20.0 * frame_ms - 0.5, "cue 0 duration not clamped to >= 20f: {dur0}");
    let gap01 = report.fixed_cues[1].start_ms - report.fixed_cues[0].end_ms;
    assert!((gap01 - 2.0 * frame_ms).abs() < 0.5, "cue 0->1 gap not closed to 2f: {gap01}");
    let gap12 = report.fixed_cues[2].start_ms - report.fixed_cues[1].end_ms;
    assert!(gap12 >= 2.0 * frame_ms - 0.5, "gap 1-2 too small: {gap12}");
    let gap23 = report.fixed_cues[3].start_ms - report.fixed_cues[2].end_ms;
    assert!((gap23 - 2.0 * frame_ms).abs() < 0.5, "gap 2-3 not closed to 2f: {gap23}");
    assert!((report.fixed_cues[4].start_ms - 5200.0).abs() < 0.5, "cue 4 not snapped to shot change");
}

#[test]
fn devanagari_conjunct_and_matra_never_split_on_wrap() {
    let clusters_ksh = segment_grapheme_clusters("क्षत्रिय");
    assert!(clusters_ksh.iter().any(|c| c.contains('\u{094D}')), "virama must stay bonded: {clusters_ksh:?}");
    let clusters_namaste = segment_grapheme_clusters("नमस्ते");
    assert!(
        clusters_namaste.iter().any(|c| c == "स्ते"),
        "expected atomic स्ते cluster, got {clusters_namaste:?}"
    );

    let wrapped = wrap_lines_grapheme_safe("क्षत्रिय नमस्ते भारत देश", 6);
    for line in &wrapped {
        assert!(!line.starts_with('\u{094D}'), "line starts with orphaned virama: {line}");
        assert!(!line.starts_with('\u{0947}'), "line starts with orphaned matra: {line}");
        assert!(!line.ends_with('\u{094D}'), "line ends with dangling virama: {line}");
    }
    let rejoined = wrapped.join(" ");
    assert!(rejoined.contains("क्षत्रिय"));
    assert!(rejoined.contains("नमस्ते"));
}

#[test]
fn arabic_latin_bidi_fsi_pdi_isolation_and_json_roundtrip() {
    let mixed = "مرحبا 2026 CapStudio";
    let isolated = isolate_arabic_bidi(mixed);
    assert!(isolated.starts_with(BIDI_FSI));
    assert!(isolated.ends_with(BIDI_PDI));
    // Calling again does not double-wrap
    assert_eq!(isolate_arabic_bidi(&isolated), isolated);

    let req = CaptionComplianceRequest {
        standard: CaptionStandard::Cea708,
        fps: 24.0,
        cues: vec![CaptionCue {
            index: 0,
            start_ms: 0.0,
            end_ms: 2500.0,
            text: mixed.to_owned(),
        }],
        shot_changes_ms: vec![],
        cps_latin_override: None,
        cps_cjk_indic_override: None,
        auto_fix: true,
    };

    let req_json = serde_json::to_string(&req).expect("serialize request");
    let out_json = capstudio_caption_compliance_json(&req_json).expect("json entrypoint succeeds");
    let report: CaptionComplianceReport = serde_json::from_str(&out_json).expect("deserialize report");
    assert!(report.violations.iter().any(|v| v.rule_code == "BIDI_ISOLATE_MISSING"));
    assert!(report.fixed_cues[0].text.starts_with(BIDI_FSI));
    assert!(report.fixed_cues[0].text.ends_with(BIDI_PDI));
}
