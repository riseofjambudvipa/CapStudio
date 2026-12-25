// SPDX-License-Identifier: Apache-2.0

//! E2E CLI integration tests for M27.7 (`bloom-blur-demo`, `kalman-track-demo`,
//! `true-peak-limit-demo`, `markers-chapters-demo`, `adm-bwf-demo`).

use std::process::Command;

use serde_json::Value;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_capstudio-cli")
}

#[test]
fn cli_m27_all_five_subcommands_succeed_with_json() {
    // 1. bloom-blur-demo
    let bb = Command::new(cli_bin())
        .args(["bloom-blur-demo", "--json"])
        .output()
        .expect("run bloom-blur-demo");
    assert!(bb.status.success(), "stderr: {}", String::from_utf8_lossy(&bb.stderr));
    let bbv: Value = serde_json::from_slice(&bb.stdout).expect("bloom-blur json");
    assert_eq!(bbv["ok"], true);
    assert_eq!(bbv["wgsl_validated"], true);
    assert_eq!(bbv["identity_bypass"], false);
    assert_eq!(bbv["bloom_applied"], true);
    assert_eq!(bbv["motion_blur_applied"], true);
    assert!(
        bbv["horizontal_energy"].as_u64().unwrap_or(0)
            > bbv["vertical_energy"].as_u64().unwrap_or(u64::MAX)
    );

    // 2. kalman-track-demo
    let kt = Command::new(cli_bin())
        .args(["kalman-track-demo", "--json"])
        .output()
        .expect("run kalman-track-demo");
    assert!(kt.status.success(), "stderr: {}", String::from_utf8_lossy(&kt.stderr));
    let ktv: Value = serde_json::from_slice(&kt.stdout).expect("kalman-track json");
    assert_eq!(ktv["ok"], true);
    assert_eq!(ktv["frames_processed"], 8);
    assert_eq!(ktv["track_count"], 1);
    assert_eq!(ktv["coasted_same_id"], true);
    assert_eq!(ktv["callout_anchor_count"], 1);
    assert!(ktv["privacy_blur_pixels_touched"].as_u64().unwrap_or(0) > 0);

    // 3. true-peak-limit-demo
    let tp = Command::new(cli_bin())
        .args(["true-peak-limit-demo", "--json"])
        .output()
        .expect("run true-peak-limit-demo");
    assert!(tp.status.success(), "stderr: {}", String::from_utf8_lossy(&tp.stderr));
    let tpv: Value = serde_json::from_slice(&tp.stdout).expect("true-peak json");
    assert_eq!(tpv["ok"], true);
    assert!(tpv["input_true_peak_dbtp"].as_f64().unwrap_or(0.0) > 2.5);
    assert!(tpv["output_true_peak_dbtp"].as_f64().unwrap_or(0.0) <= -0.95);
    assert!(tpv["samples_attenuated"].as_u64().unwrap_or(0) > 0);

    // 4. markers-chapters-demo
    let mc = Command::new(cli_bin())
        .args(["markers-chapters-demo", "--json"])
        .output()
        .expect("run markers-chapters-demo");
    assert!(mc.status.success(), "stderr: {}", String::from_utf8_lossy(&mc.stderr));
    let mcv: Value = serde_json::from_slice(&mc.stdout).expect("markers-chapters json");
    assert_eq!(mcv["ok"], true);
    assert_eq!(mcv["marker_count"], 3);
    assert_eq!(mcv["chapter_count"], 3);
    assert_eq!(mcv["valid_youtube"], true);
    assert_eq!(mcv["issue_count"], 0);
    assert!(mcv["csv_lines"].as_u64().unwrap_or(0) >= 4);
    assert_eq!(mcv["edl_note_lines"], 3);

    // 5. adm-bwf-demo
    let adm = Command::new(cli_bin())
        .args(["adm-bwf-demo", "--json"])
        .output()
        .expect("run adm-bwf-demo");
    assert!(adm.status.success(), "stderr: {}", String::from_utf8_lossy(&adm.stderr));
    let admv: Value = serde_json::from_slice(&adm.stdout).expect("adm-bwf json");
    assert_eq!(admv["ok"], true);
    assert_eq!(admv["valid"], true);
    assert_eq!(admv["roundtrip_valid"], true);
    assert_eq!(admv["track_uid_count"], 13);
    assert_eq!(admv["chna_uid_count"], 13);
    assert!(admv["axml_bytes"].as_u64().unwrap_or(0) > 0);
    assert!(admv["chna_bytes"].as_u64().unwrap_or(0) > 0);
}

#[test]
fn cli_m27_rejects_unknown_flags() {
    for sub in [
        "bloom-blur-demo",
        "kalman-track-demo",
        "true-peak-limit-demo",
        "markers-chapters-demo",
        "adm-bwf-demo",
    ] {
        let out = Command::new(cli_bin())
            .args([sub, "--bogus-flag"])
            .output()
            .expect("run subcommand with bogus flag");
        assert!(!out.status.success(), "{sub} should reject unknown flag");
    }
}
