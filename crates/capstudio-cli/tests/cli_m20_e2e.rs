// SPDX-License-Identifier: Apache-2.0

//! End-to-end CLI tests for Milestone 20.9 `m19-probe` and `m20-probe` subcommands.

use std::process::Command;

use serde_json::Value;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_capstudio-cli")
}

#[test]
fn m19_probe_emits_valid_deterministic_json() {
    let out1 = Command::new(cli_bin())
        .arg("m19-probe")
        .output()
        .expect("run m19-probe first");
    assert!(
        out1.status.success(),
        "m19-probe failed: stderr={}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let out2 = Command::new(cli_bin())
        .args(["m19-probe", "--json"])
        .output()
        .expect("run m19-probe second");
    assert!(out2.status.success());
    assert_eq!(out1.stdout, out2.stdout, "m19-probe must be deterministic");

    let json: Value = serde_json::from_slice(&out1.stdout).expect("parse m19-probe JSON");
    assert_eq!(json["milestone"], "M19");
    assert_eq!(json["all_passed"], true);
    assert_eq!(json["film_emulation"]["wgsl_validated"], true);
    assert_eq!(json["assist_overlay"]["mode"], "false_color");
    assert!(json["smart_cache_plan"]["cache_hits"].as_array().is_some());
    assert_eq!(json["multiband_dynamics"]["frames"], 4_800);
}

#[test]
fn m20_probe_emits_valid_deterministic_json() {
    let out1 = Command::new(cli_bin())
        .arg("m20-probe")
        .output()
        .expect("run m20-probe first");
    assert!(
        out1.status.success(),
        "m20-probe failed: stderr={}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let out2 = Command::new(cli_bin())
        .args(["m20-probe", "--json"])
        .output()
        .expect("run m20-probe second");
    assert!(out2.status.success());
    assert_eq!(out1.stdout, out2.stdout, "m20-probe must be deterministic");

    let json: Value = serde_json::from_slice(&out1.stdout).expect("parse m20-probe JSON");
    assert_eq!(json["milestone"], "M20");
    assert_eq!(json["all_passed"], true);
    assert_eq!(json["camera_idt_lut"]["wgsl_validated"], true);
    assert_eq!(json["compound_clips"]["flattened_clip_count"], 1);
    assert_eq!(json["spatial_binaural"]["stereo_samples"], 4_800);
    assert_eq!(json["scene_cut_detector"]["hard_cut_frames"], serde_json::json!([3]));
    assert_eq!(json["parallax_25d"]["wgsl_validated"], true);
    assert_eq!(json["parallax_25d"]["layers_composited"], 2);
}

#[test]
fn m19_and_m20_probes_fail_closed_on_invalid_flags() {
    for cmd in ["m19-probe", "m20-probe"] {
        let out = Command::new(cli_bin())
            .args([cmd, "--unknown-flag"])
            .output()
            .expect("run probe with invalid flag");
        assert!(
            !out.status.success(),
            "{cmd} must fail closed on invalid flags"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("unknown"),
            "expected error message mentioning unknown flag, got: {stderr}"
        );
    }
}
