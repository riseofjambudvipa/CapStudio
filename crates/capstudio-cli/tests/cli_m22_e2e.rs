// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Live E2E Tests for M22 CLI Subcommands
// Test Suite:  crates/capstudio-cli/tests/cli_m22_e2e.rs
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
    std::env::temp_dir().join(format!("capstudio_m22_cli_{nanos}_{name}"))
}

#[test]
fn cli_m22_probe_emits_valid_deterministic_json() {
    let out = Command::new(cli_bin())
        .args(["m22-probe", "--json"])
        .output()
        .expect("run capstudio-cli m22-probe");
    assert!(
        out.status.success(),
        "m22-probe failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: Value = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert_eq!(parsed["milestone"], "M22");
    assert_eq!(parsed["asc_cdl_rgc"]["wgsl_validated"], true);
    assert!(parsed["planar_homography"]["inlier_count"].as_u64().unwrap_or(0) >= 6);
    assert_eq!(parsed["ambisonics_foa"]["channels"], 4);
    assert!(parsed["ambisonics_foa"]["energy_delta"].as_f64().unwrap_or(1.0) < 1e-4);
    assert_eq!(parsed["script_to_timeline"]["segment_count"], 2);
    assert_eq!(parsed["script_to_timeline"]["unmatched_count"], 0);
    assert_eq!(parsed["edl_hdr10plus"]["edl_roundtrip_ok"], true);
    assert_eq!(parsed["edl_hdr10plus"]["fcpxml_114_valid"], true);
    assert_eq!(parsed["edl_hdr10plus"]["t35_roundtrip_ok"], true);
}

#[test]
fn cli_edl_export_and_verify_roundtrip_on_disk() {
    let edl_path = unique_temp_path("roundtrip.edl");
    let edl_str = edl_path.to_string_lossy().to_string();

    let exp = Command::new(cli_bin())
        .args(["edl-export", &edl_str])
        .output()
        .expect("run edl-export");
    assert!(
        exp.status.success(),
        "edl-export failed: {}",
        String::from_utf8_lossy(&exp.stderr)
    );
    let exp_json: Value = serde_json::from_slice(&exp.stdout).expect("export JSON");
    assert_eq!(exp_json["event_count"], 2);
    assert_eq!(exp_json["fcpxml_114_valid"], true);

    let ver = Command::new(cli_bin())
        .args(["edl-verify", &edl_str])
        .output()
        .expect("run edl-verify");
    assert!(
        ver.status.success(),
        "edl-verify failed: {}",
        String::from_utf8_lossy(&ver.stderr)
    );
    let ver_json: Value = serde_json::from_slice(&ver.stdout).expect("verify JSON");
    assert_eq!(ver_json["event_count"], 2);
    assert_eq!(ver_json["edl_roundtrip_ok"], true);
    assert_eq!(ver_json["fcpxml_114_valid"], true);

    let _ = fs::remove_file(&edl_path);
}

#[test]
fn cli_m22_negative_guards_fail_closed() {
    let bad_flag = Command::new(cli_bin())
        .args(["m22-probe", "--bogus"])
        .output()
        .expect("run bad flag");
    assert!(!bad_flag.status.success());

    let traversal = Command::new(cli_bin())
        .args(["edl-export", "../escape.edl"])
        .output()
        .expect("run path traversal");
    assert!(!traversal.status.success());

    let bad_ext = Command::new(cli_bin())
        .args(["edl-export", "not_edl.txt"])
        .output()
        .expect("run bad ext");
    assert!(!bad_ext.status.success());

    let corrupt_path = unique_temp_path("corrupt.edl");
    fs::write(&corrupt_path, "INVALID EDL PAYLOAD\n").expect("write corrupt");
    let ver = Command::new(cli_bin())
        .args(["edl-verify", &corrupt_path.to_string_lossy()])
        .output()
        .expect("run corrupt verify");
    assert!(!ver.status.success());
    let _ = fs::remove_file(&corrupt_path);
}
