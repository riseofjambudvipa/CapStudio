// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Live E2E Tests for M23 CLI Subcommands
// Test Suite:  crates/capstudio-cli/tests/cli_m23_e2e.rs
// =============================================================================

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_capstudio-cli")
}

fn unique_temp_path(name: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("capstudio_m23_cli_{nanos}_{name}"))
}

#[test]
fn cli_m23_probe_emits_valid_deterministic_json() {
    let out = Command::new(cli_bin())
        .args(["m23-probe", "--json"])
        .output()
        .expect("run capstudio-cli m23-probe");
    assert!(
        out.status.success(),
        "m23-probe failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: Value = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert_eq!(parsed["milestone"], "M23");
    assert_eq!(parsed["status"], "ok");
    assert_eq!(parsed["multicam_sync"]["accepted"], true);
    assert!(parsed["multicam_sync"]["psr"].as_f64().unwrap_or(0.0) >= 6.0);
    assert_eq!(parsed["lut_cube_cie"]["wgsl_validated"], true);
    assert_eq!(parsed["lut_cube_cie"]["histogram_dim"], 64);
    assert!(parsed["gyro_stabilize"]["frame_count"].as_u64().unwrap_or(0) > 0);
    let zoom = parsed["gyro_stabilize"]["auto_zoom"].as_f64().unwrap_or(0.0);
    let max_zoom = parsed["gyro_stabilize"]["max_zoom"].as_f64().unwrap_or(1.0);
    assert!((1.0..=max_zoom).contains(&zoom));
    assert!(
        parsed["dynamic_eq_isolate"]["stft_frames_processed"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
    assert_eq!(parsed["caption_compliance"]["devanagari_virama_intact"], true);
    assert_eq!(parsed["caption_compliance"]["arabic_bidi_isolated"], true);
}

#[test]
fn cli_lut_verify_inline_and_file() {
    let inline = Command::new(cli_bin())
        .args(["lut-verify", "--json"])
        .output()
        .expect("run lut-verify inline");
    assert!(
        inline.status.success(),
        "lut-verify inline failed: {}",
        String::from_utf8_lossy(&inline.stderr)
    );
    let j: Value = serde_json::from_slice(&inline.stdout).expect("inline JSON");
    assert_eq!(j["status"], "ok");
    assert_eq!(j["source"], "inline");
    assert_eq!(j["kind"], "lut3d");
    assert_eq!(j["size"], 3);
    assert_eq!(j["wgsl_validated"], true);
    assert_eq!(j["histogram_dim"], 64);
    assert_eq!(j["rec709_violations"], 0);

    let cube_path = unique_temp_path("wide_1d.cube");
    let cube_text = "TITLE \"Wide 1D\"\nLUT_1D_SIZE 4\n0.0 0.0 0.0\n0.333 0.333 0.333\n0.666 0.666 0.666\n1.35 -0.20 0.05\n";
    fs::write(&cube_path, cube_text).expect("write cube");
    let file_out = Command::new(cli_bin())
        .args(["lut-verify", "--file", &cube_path.to_string_lossy()])
        .output()
        .expect("run lut-verify --file");
    let _ = fs::remove_file(&cube_path);
    assert!(
        file_out.status.success(),
        "lut-verify --file failed: {}",
        String::from_utf8_lossy(&file_out.stderr)
    );
    let fj: Value = serde_json::from_slice(&file_out.stdout).expect("file JSON");
    assert_eq!(fj["status"], "ok");
    assert_eq!(fj["source"], "file");
    assert_eq!(fj["kind"], "lut1d");
    assert_eq!(fj["size"], 4);
    assert!(fj["rec709_violations"].as_u64().unwrap_or(0) >= 1);
}

#[test]
fn cli_caption_audit_supports_all_standards() {
    for (args, expected) in [
        (vec!["caption-audit"], "netflix_timed_text"),
        (vec!["caption-audit", "--standard", "cea608"], "cea608"),
        (vec!["caption-audit", "--standard", "cea708"], "cea708"),
        (vec!["caption-audit", "--standard", "ebu_tt_d"], "ebu_tt_d"),
        (
            vec!["caption-audit", "--json", "--standard", "netflix_timed_text"],
            "netflix_timed_text",
        ),
    ] {
        let out = Command::new(cli_bin())
            .args(&args)
            .output()
            .expect("run caption-audit");
        assert!(
            out.status.success(),
            "caption-audit {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let j: Value = serde_json::from_slice(&out.stdout).expect("caption JSON");
        assert_eq!(j["status"], "ok");
        assert_eq!(j["standard"], expected);
        assert_eq!(j["devanagari_virama_intact"], true);
        assert_eq!(j["arabic_bidi_isolated"], true);
    }
}

#[test]
fn cli_m23_negative_guards_fail_closed() {
    let bad_flag = Command::new(cli_bin())
        .args(["m23-probe", "--bogus"])
        .output()
        .expect("run bad flag");
    assert!(!bad_flag.status.success());

    let traversal = Command::new(cli_bin())
        .args(["lut-verify", "--file", "../escape.cube"])
        .output()
        .expect("run path traversal");
    assert!(!traversal.status.success());

    let bad_std = Command::new(cli_bin())
        .args(["caption-audit", "--standard", "bogus"])
        .output()
        .expect("run bad standard");
    assert!(!bad_std.status.success());

    let corrupt_path = unique_temp_path("corrupt.cube");
    fs::write(&corrupt_path, "INVALID CUBE DATA\n").expect("write corrupt");
    let corrupt_out = Command::new(cli_bin())
        .args(["lut-verify", "--file", &corrupt_path.to_string_lossy()])
        .output()
        .expect("run corrupt cube");
    let _ = fs::remove_file(&corrupt_path);
    assert!(!corrupt_out.status.success());
}
