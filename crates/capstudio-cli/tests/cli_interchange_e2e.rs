// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::env;
use std::fs;
use std::process::{self, Command, Output};

use serde_json::Value;

fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_capstudio-cli"))
        .args(args)
        .output()
        .expect("failed to execute compiled capstudio-cli binary")
}

#[test]
fn cli_help_documents_interchange_subcommands() {
    let out = run_cli(&["--help"]);
    assert!(out.status.success(), "--help exited non-zero");
    let text = String::from_utf8(out.stdout).expect("help output must be UTF-8");
    assert!(text.contains("interchange-export"));
    assert!(text.contains("interchange-verify"));
}

#[test]
fn cli_interchange_otio_export_and_verify_roundtrip_succeeds() {
    let path = env::temp_dir().join(format!(
        "capstudio_cli_interchange_roundtrip_{}.otio",
        process::id()
    ));
    let path_str = path.to_str().expect("temp path must be UTF-8");

    let export_out = run_cli(&["interchange-export", "otio", path_str]);
    assert!(
        export_out.status.success(),
        "interchange-export otio failed: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let export_json: Value = serde_json::from_slice(&export_out.stdout)
        .expect("interchange-export otio must emit valid JSON");
    assert_eq!(export_json["format"], "otio");
    assert_eq!(export_json["timebase"], "30000/1001");
    assert_eq!(export_json["drop_frame"], true);
    assert_eq!(export_json["start_timecode"], "01:00:00;00");
    assert_eq!(export_json["track_count"], 2);
    assert_eq!(export_json["video_track_count"], 1);
    assert_eq!(export_json["audio_track_count"], 1);
    assert_eq!(export_json["clip_count"], 3);
    assert_eq!(export_json["marker_count"], 2);

    let disk_raw = fs::read_to_string(&path).expect("exported .otio file must exist on disk");
    let disk_json: Value =
        serde_json::from_str(&disk_raw).expect("exported .otio file must be valid JSON");
    assert_eq!(disk_json["OTIO_SCHEMA"], "Timeline.1");
    assert_eq!(
        export_json["bytes_written"].as_u64(),
        Some(disk_raw.len() as u64)
    );

    let verify_out = run_cli(&["interchange-verify", "otio", path_str]);
    assert!(
        verify_out.status.success(),
        "interchange-verify otio failed: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let verify_json: Value = serde_json::from_slice(&verify_out.stdout)
        .expect("interchange-verify otio must emit valid JSON");
    assert_eq!(verify_json["valid"], true);
    assert_eq!(verify_json["format"], "otio");
    assert_eq!(verify_json["schema"], "Timeline.1");
    assert_eq!(verify_json["track_count"], 2);
    assert_eq!(verify_json["video_track_count"], 1);
    assert_eq!(verify_json["audio_track_count"], 1);
    assert_eq!(verify_json["clip_count"], 3);
    assert_eq!(verify_json["transition_count"], 1);
    assert_eq!(verify_json["marker_count"], 2);
    assert_eq!(verify_json["start_timecode"], "01:00:00;00");
    assert_eq!(verify_json["has_capstudio_metadata"], true);

    let _ = fs::remove_file(&path);
}

#[test]
fn cli_interchange_fcpxml_export_and_verify_roundtrip_succeeds() {
    let path = env::temp_dir().join(format!(
        "capstudio_cli_interchange_roundtrip_{}.fcpxml",
        process::id()
    ));
    let path_str = path.to_str().expect("temp path must be UTF-8");

    let export_out = run_cli(&["interchange-export", "fcpxml", path_str]);
    assert!(
        export_out.status.success(),
        "interchange-export fcpxml failed: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let export_json: Value = serde_json::from_slice(&export_out.stdout)
        .expect("interchange-export fcpxml must emit valid JSON");
    assert_eq!(export_json["format"], "fcpxml");
    assert_eq!(export_json["spec_version"], "1.11");
    assert_eq!(export_json["timebase"], "30000/1001");
    assert_eq!(export_json["tc_format"], "DF");
    assert_eq!(export_json["start_timecode"], "01:00:00;00");
    assert_eq!(export_json["clip_count"], 3);
    assert_eq!(export_json["video_clip_count"], 2);
    assert_eq!(export_json["audio_clip_count"], 1);
    assert_eq!(export_json["marker_count"], 2);

    let disk_xml = fs::read_to_string(&path).expect("exported .fcpxml file must exist on disk");
    assert!(disk_xml.contains("<fcpxml version=\"1.11\""));
    assert!(disk_xml.contains("<sequence"));
    assert!(disk_xml.contains("tcFormat=\"DF\""));
    assert_eq!(
        export_json["bytes_written"].as_u64(),
        Some(disk_xml.len() as u64)
    );

    let verify_out = run_cli(&["interchange-verify", "fcpxml", path_str]);
    assert!(
        verify_out.status.success(),
        "interchange-verify fcpxml failed: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let verify_json: Value = serde_json::from_slice(&verify_out.stdout)
        .expect("interchange-verify fcpxml must emit valid JSON");
    assert_eq!(verify_json["valid"], true);
    assert_eq!(verify_json["format"], "fcpxml");
    assert_eq!(verify_json["spec_version"], "1.11");
    assert_eq!(verify_json["timebase"], "30000/1001");
    assert_eq!(verify_json["tc_format"], "DF");
    assert_eq!(verify_json["start_timecode"], "01:00:00;00");
    assert_eq!(verify_json["format_count"], 1);
    assert_eq!(verify_json["asset_count"], 3);
    assert_eq!(verify_json["clip_count"], 3);
    assert_eq!(verify_json["video_clip_count"], 2);
    assert_eq!(verify_json["audio_clip_count"], 1);
    assert_eq!(verify_json["marker_count"], 2);

    let _ = fs::remove_file(&path);
}

#[test]
fn cli_interchange_fail_closed_on_invalid_inputs() {
    let pid = process::id();
    let empty_otio = env::temp_dir().join(format!("capstudio_cli_empty_{pid}.otio"));
    let corrupt_otio = env::temp_dir().join(format!("capstudio_cli_corrupt_{pid}.otio"));
    let corrupt_fcpxml = env::temp_dir().join(format!("capstudio_cli_corrupt_{pid}.fcpxml"));
    fs::write(&empty_otio, "").expect("write empty .otio");
    fs::write(&corrupt_otio, "{ \"OTIO_SCHEMA\": \"NotATimeline.9\" }")
        .expect("write corrupt .otio");
    fs::write(&corrupt_fcpxml, "<not-fcpxml><broken/></not-fcpxml>")
        .expect("write corrupt .fcpxml");

    // Missing arguments
    assert!(!run_cli(&["interchange-export"]).status.success());
    assert!(!run_cli(&["interchange-export", "otio"]).status.success());
    assert!(!run_cli(&["interchange-verify"]).status.success());
    assert!(!run_cli(&["interchange-verify", "otio"]).status.success());

    // Path traversal guards
    assert!(!run_cli(&["interchange-export", "otio", "../evil.otio"]).status.success());
    assert!(!run_cli(&["interchange-export", "fcpxml", "../evil.fcpxml"]).status.success());
    assert!(!run_cli(&["interchange-verify", "otio", "../evil.otio"]).status.success());
    assert!(!run_cli(&["interchange-verify", "fcpxml", "../evil.fcpxml"]).status.success());

    // Wrong / mismatched extension guards
    assert!(!run_cli(&["interchange-export", "otio", "wrong.fcpxml"]).status.success());
    assert!(!run_cli(&["interchange-export", "fcpxml", "wrong.otio"]).status.success());
    assert!(!run_cli(&["interchange-export", "otio", "wrong.json"]).status.success());
    assert!(!run_cli(&["interchange-verify", "otio", "wrong.xml"]).status.success());

    // Unknown format
    assert!(!run_cli(&["interchange-export", "edl", "out.edl"]).status.success());
    assert!(!run_cli(&["interchange-verify", "aaf", "in.aaf"]).status.success());

    // Empty / corrupt / missing files
    assert!(
        !run_cli(&[
            "interchange-verify",
            "otio",
            empty_otio.to_str().expect("UTF-8"),
        ])
        .status
        .success()
    );
    assert!(
        !run_cli(&[
            "interchange-verify",
            "otio",
            corrupt_otio.to_str().expect("UTF-8"),
        ])
        .status
        .success()
    );
    assert!(
        !run_cli(&[
            "interchange-verify",
            "fcpxml",
            corrupt_fcpxml.to_str().expect("UTF-8"),
        ])
        .status
        .success()
    );
    assert!(
        !run_cli(&["interchange-verify", "otio", "nonexistent_capstudio_99999.otio"])
            .status
            .success()
    );
    assert!(
        !run_cli(&[
            "interchange-verify",
            "fcpxml",
            "nonexistent_capstudio_99999.fcpxml",
        ])
        .status
        .success()
    );

    let _ = fs::remove_file(&empty_otio);
    let _ = fs::remove_file(&corrupt_otio);
    let _ = fs::remove_file(&corrupt_fcpxml);
}
