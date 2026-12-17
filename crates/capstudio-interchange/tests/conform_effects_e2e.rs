// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 16.5b OTIO 0.18 and FCPXML 1.11-1.13 conform effects,
//! audio role lanes, nested compounds, diagnostics, and fail-closed validation.

use capstudio_interchange::{
    AudioRoleLane, ConformClip, ConformSeverity, OTIO_SCHEMA_FREEZE_FRAME,
    OTIO_SCHEMA_LINEAR_TIME_WARP, OTIO_SCHEMA_STACK, TimeEffect, export_fcpxml_conform,
    export_otio_018_conform, import_fcpxml_conform, import_otio_018_conform,
};

fn sample_nested_compound() -> ConformClip {
    ConformClip {
        name: "Master_Compound".to_owned(),
        duration_frames: 240,
        fps: 24.0,
        effects: vec![TimeEffect::linear_time_warp(2.0).expect("valid 2x warp")],
        audio_role: Some(AudioRoleLane::Dialogue { lane: -1 }),
        nested_children: vec![
            ConformClip {
                name: "B_Roll_Freeze".to_owned(),
                duration_frames: 120,
                fps: 24.0,
                effects: vec![TimeEffect::freeze_frame(48).expect("valid 48f freeze")],
                audio_role: Some(AudioRoleLane::Ambience { lane: -2 }),
                nested_children: vec![],
            },
            ConformClip {
                name: "Score_Stem".to_owned(),
                duration_frames: 240,
                fps: 24.0,
                effects: vec![TimeEffect::linear_time_warp(0.5).expect("valid 0.5x slowmo")],
                audio_role: Some(AudioRoleLane::Music { lane: -3 }),
                nested_children: vec![],
            },
            ConformClip {
                name: "Sfx_Hit".to_owned(),
                duration_frames: 30,
                fps: 24.0,
                effects: vec![],
                audio_role: Some(AudioRoleLane::Effects { lane: -4 }),
                nested_children: vec![],
            },
        ],
    }
}

#[test]
fn otio_018_nested_stack_effects_and_roles_roundtrip_losslessly() {
    let original = sample_nested_compound();
    let (json, export_report) =
        export_otio_018_conform(&original).expect("OTIO 0.18 export succeeds");
    assert!(export_report.is_lossless());
    assert!(json.contains(OTIO_SCHEMA_STACK));
    assert!(json.contains(OTIO_SCHEMA_LINEAR_TIME_WARP));
    assert!(json.contains(OTIO_SCHEMA_FREEZE_FRAME));

    let (parsed, import_report) =
        import_otio_018_conform(&json).expect("OTIO 0.18 import succeeds");
    assert!(import_report.is_lossless());
    assert_eq!(parsed, original);
}

#[test]
fn fcpxml_111_through_113_timemap_conform_rate_and_roles_roundtrip() {
    let original = sample_nested_compound();
    for version in ["1.11", "1.12", "1.13"] {
        let (xml, export_report) =
            export_fcpxml_conform(&original, version).expect("FCPXML export succeeds");
        assert!(export_report.is_lossless());
        assert!(xml.contains(&format!("version=\"{version}\"")));
        assert!(xml.contains("<conform-rate"));
        assert!(xml.contains("<timeMap"));
        assert!(xml.contains("role=\"dialogue\""));
        assert!(xml.contains("role=\"music\""));
        assert!(xml.contains("role=\"effects\""));
        assert!(xml.contains("role=\"ambience\""));

        let (parsed, import_report) =
            import_fcpxml_conform(&xml).expect("FCPXML import succeeds");
        assert!(import_report.is_lossless());
        assert_eq!(parsed.name, original.name);
        assert_eq!(parsed.audio_role, original.audio_role);
        assert_eq!(parsed.nested_children.len(), 3);
        assert_eq!(
            parsed.nested_children[0].effects,
            vec![TimeEffect::FreezeFrame { hold_frames: 48 }]
        );
        match parsed.effects[0] {
            TimeEffect::LinearTimeWarp { time_scalar } => {
                assert!((time_scalar - 2.0).abs() < 1e-9);
            }
            _ => panic!("expected LinearTimeWarp on root compound"),
        }
    }
}

#[test]
fn unsupported_otio_and_fcpxml_features_emit_structured_diagnostics() {
    let otio_with_unknown = r#"{
        "OTIO_SCHEMA": "Clip.2",
        "name": "StyledClip",
        "source_range": {
            "OTIO_SCHEMA": "TimeRange.1",
            "start_time": { "OTIO_SCHEMA": "RationalTime.1", "value": 0.0, "rate": 30.0 },
            "duration": { "OTIO_SCHEMA": "RationalTime.1", "value": 90.0, "rate": 30.0 }
        },
        "effects": [
            { "OTIO_SCHEMA": "BezierSpeedRamp.1", "name": "Curve" },
            { "OTIO_SCHEMA": "LinearTimeWarp.1", "time_scalar": 1.5 }
        ],
        "metadata": {
            "capstudio": { "audio_role": "foley_custom", "audio_lane": -5 }
        }
    }"#;
    let (clip, report) =
        import_otio_018_conform(otio_with_unknown).expect("import succeeds with diagnostics");
    assert_eq!(clip.effects.len(), 1);
    assert!(clip.audio_role.is_none());
    assert!(!report.is_lossless());
    assert!(report.has_lossy_drops());
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.severity == ConformSeverity::LossyDrop && d.code == "OTIO_UNSUPPORTED_EFFECT")
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.severity == ConformSeverity::Warning && d.code == "OTIO_UNKNOWN_AUDIO_ROLE")
    );

    let fcpxml_with_unknown = r#"<?xml version="1.0" encoding="UTF-8"?>
    <fcpxml version="1.13">
      <clip name="GradedClip" duration="60f" fps="30" role="dialogue.dialogue-1" lane="-1">
        <filter-video name="OpticalFlow"/>
        <timeMap>
          <timept time="0s" value="0s" interp="linear"/>
          <timept time="2s" value="4s" interp="smooth2"/>
        </timeMap>
      </clip>
    </fcpxml>"#;
    let (fclip, freport) =
        import_fcpxml_conform(fcpxml_with_unknown).expect("FCPXML import succeeds with warnings");
    assert_eq!(fclip.audio_role, Some(AudioRoleLane::Dialogue { lane: -1 }));
    assert!(freport.has_lossy_drops());
    assert!(
        freport
            .diagnostics
            .iter()
            .any(|d| d.code == "FCPXML_UNSUPPORTED_ELEMENT")
    );
    assert!(
        freport
            .diagnostics
            .iter()
            .any(|d| d.code == "FCPXML_NONLINEAR_TIMEMAP")
    );
}

#[test]
fn fail_closed_on_invalid_time_scalar_hold_frames_and_corrupt_payloads() {
    assert!(TimeEffect::linear_time_warp(0.0).is_err());
    assert!(TimeEffect::linear_time_warp(-1.25).is_err());
    assert!(TimeEffect::linear_time_warp(f64::NAN).is_err());
    assert!(TimeEffect::linear_time_warp(f64::INFINITY).is_err());
    assert!(TimeEffect::freeze_frame(0).is_err());

    // Corrupt OTIO JSON and invalid scalar/hold_frames inside JSON
    assert!(import_otio_018_conform("{not valid json").is_err());
    let zero_scalar_otio = r#"{
        "OTIO_SCHEMA": "Clip.2",
        "name": "BadWarp",
        "source_range": { "duration": { "value": 30.0, "rate": 30.0 } },
        "effects": [{ "OTIO_SCHEMA": "LinearTimeWarp.1", "time_scalar": 0.0 }]
    }"#;
    assert!(import_otio_018_conform(zero_scalar_otio).is_err());

    let zero_hold_otio = r#"{
        "OTIO_SCHEMA": "Clip.2",
        "name": "BadFreeze",
        "source_range": { "duration": { "value": 30.0, "rate": 30.0 } },
        "effects": [{ "OTIO_SCHEMA": "FreezeFrame.1", "metadata": { "capstudio": { "hold_frames": 0 } } }]
    }"#;
    assert!(import_otio_018_conform(zero_hold_otio).is_err());

    // Corrupt FCPXML, unsupported version, and negative/zero timept
    assert!(import_fcpxml_conform("<fcpxml version=\"1.11\"><clip").is_err());
    assert!(export_fcpxml_conform(&sample_nested_compound(), "1.9").is_err());
    let bad_fcpxml_scalar = r#"<fcpxml version="1.12">
      <clip name="Bad" duration="30f" fps="30">
        <timeMap>
          <timept time="0s" value="0s" interp="linear"/>
          <timept time="1s" value="-2s" interp="linear"/>
        </timeMap>
      </clip>
    </fcpxml>"#;
    assert!(import_fcpxml_conform(bad_fcpxml_scalar).is_err());
}
