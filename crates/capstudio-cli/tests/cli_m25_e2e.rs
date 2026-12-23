// SPDX-License-Identifier: Apache-2.0

//! E2E CLI integration tests for M25.7 (`m25-probe`, `ale-inspect`, `take-comp`).

use std::fs;
use std::process::Command;

use serde_json::Value;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_capstudio-cli")
}

#[test]
fn cli_m25_probe_ale_inspect_and_take_comp_succeed() {
    let probe = Command::new(cli_bin())
        .args(["m25-probe", "--json"])
        .output()
        .expect("run m25-probe");
    assert!(probe.status.success(), "stderr: {}", String::from_utf8_lossy(&probe.stderr));
    let v: Value = serde_json::from_slice(&probe.stdout).expect("m25-probe json");
    assert_eq!(v["ok"], true);
    assert_eq!(v["m25_1_hue_curves"]["wgsl_validated"], true);
    assert!(v["m25_1_hue_curves"]["cpu_lut_max_diff_lsb"].as_u64().unwrap_or(99) <= 1);
    assert_eq!(v["m25_3_fdn_reverb"]["prime_delay_count"], 8);
    assert_eq!(v["m25_4_take_comping"]["duration_conserved"], true);
    assert_eq!(v["m25_5_ale_dailies"]["roundtrip_ok"], true);

    // Built-in ALE sample
    let ale = Command::new(cli_bin())
        .args(["ale-inspect", "--json"])
        .output()
        .expect("run ale-inspect");
    assert!(ale.status.success());
    let av: Value = serde_json::from_slice(&ale.stdout).expect("ale json");
    assert_eq!(av["ok"], true);
    assert_eq!(av["row_count"], 2);
    assert_eq!(av["cdl_row_count"], 2);
    assert_eq!(av["roundtrip_ok"], true);

    // Real .ale file on disk
    let tmp_ale = std::env::temp_dir().join("capstudio_cli_m25_test.ale");
    let sample = concat!(
        "Heading\n",
        "FIELD_DELIM\tTABS\n",
        "FPS\t24\n\n",
        "Column\n",
        "Name\tTracks\tStart\tEnd\tASC_SOP\tASC_SAT\n\n",
        "Data\n",
        "B001C001\tVA1\t01:00:00:00\t01:00:02:00\t((1.0 1.0 1.0)(0.0 0.0 0.0)(1.0 1.0 1.0))\t1.05\n"
    );
    fs::write(&tmp_ale, sample).expect("write temp ale");
    let ale_file = Command::new(cli_bin())
        .args(["ale-inspect", tmp_ale.to_str().expect("utf8 path"), "--json"])
        .output()
        .expect("run ale-inspect file");
    let _ = fs::remove_file(&tmp_ale);
    assert!(ale_file.status.success(), "stderr: {}", String::from_utf8_lossy(&ale_file.stderr));
    let afv: Value = serde_json::from_slice(&ale_file.stdout).expect("ale file json");
    assert_eq!(afv["row_count"], 1);
    assert_eq!(afv["cdl_row_count"], 1);
    assert_eq!(afv["roundtrip_ok"], true);

    // Take-comp atomic Undo/Redo E2E
    let tc = Command::new(cli_bin())
        .args(["take-comp", "--json", "--active", "take_1", "--swipe", "take_3", "--xfade-ms", "20"])
        .output()
        .expect("run take-comp");
    assert!(tc.status.success(), "stderr: {}", String::from_utf8_lossy(&tc.stderr));
    let tv: Value = serde_json::from_slice(&tc.stdout).expect("take-comp json");
    assert_eq!(tv["ok"], true);
    assert_eq!(tv["duration_conserved"], true);
    assert_eq!(tv["undo_redo_ok"], true);
    assert_eq!(tv["crossfade_ms"], 20);
}

#[test]
fn cli_m25_negative_guards_fail_closed() {
    let traversal = Command::new(cli_bin())
        .args(["ale-inspect", "../escape.ale"])
        .output()
        .expect("run ale-inspect traversal");
    assert!(!traversal.status.success());

    let bad_flag = Command::new(cli_bin())
        .args(["m25-probe", "--bogus"])
        .output()
        .expect("run m25-probe bogus");
    assert!(!bad_flag.status.success());

    let bad_take = Command::new(cli_bin())
        .args(["take-comp", "--swipe", "nonexistent_take"])
        .output()
        .expect("run take-comp nonexistent");
    assert!(!bad_take.status.success());
}
