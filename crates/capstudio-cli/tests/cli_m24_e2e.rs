// SPDX-License-Identifier: Apache-2.0

//! E2E CLI integration tests for M24.7 (`m24-probe`, `reconform-diff`, `bwf-inspect`).

use std::process::Command;

use serde_json::Value;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_capstudio-cli")
}

#[test]
fn cli_m24_probe_reconform_diff_and_bwf_inspect_succeed() {
    let probe = Command::new(cli_bin())
        .args(["m24-probe", "--json"])
        .output()
        .expect("run m24-probe");
    assert!(probe.status.success(), "stderr: {}", String::from_utf8_lossy(&probe.stderr));
    let v: Value = serde_json::from_slice(&probe.stdout).expect("probe json");
    assert_eq!(v["ok"], true);
    assert_eq!(v["m24_1_lens_distortion"]["wgsl_validated"], true);
    assert_eq!(v["m24_4_reconform_diff"]["frame_conservation_ok"], true);
    assert_eq!(v["m24_5_bwf_ixml"]["bext_version"], 2);

    let diff = Command::new(cli_bin())
        .args(["reconform-diff", "--json"])
        .output()
        .expect("run reconform-diff");
    assert!(diff.status.success());
    let dv: Value = serde_json::from_slice(&diff.stdout).expect("diff json");
    assert_eq!(dv["ok"], true);
    assert_eq!(dv["frame_conservation_ok"], true);
    assert_eq!(dv["net_frame_delta"], 24);

    let bwf = Command::new(cli_bin())
        .args(["bwf-inspect", "--json"])
        .output()
        .expect("run bwf-inspect");
    assert!(bwf.status.success());
    let bv: Value = serde_json::from_slice(&bwf.stdout).expect("bwf json");
    assert_eq!(bv["ok"], true);
    assert_eq!(bv["bext"]["version"], 2);
    assert_eq!(bv["ixml"]["scene"], "10A");

    // Fail-closed on path traversal.
    let traversal = Command::new(cli_bin())
        .args(["bwf-inspect", "../escape.wav"])
        .output()
        .expect("run bwf-inspect traversal");
    assert!(!traversal.status.success());
}
