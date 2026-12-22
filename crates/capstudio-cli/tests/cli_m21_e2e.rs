// SPDX-License-Identifier: Apache-2.0

//! End-to-end CLI tests for Milestone 21.7 M21 parity subcommands and `m21-probe`.

use std::process::Command;

use serde_json::Value;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_capstudio-cli")
}

fn run_deterministic_json(cmd: &str) -> Value {
    let out1 = Command::new(cli_bin())
        .arg(cmd)
        .output()
        .expect("run subcommand first");
    assert!(
        out1.status.success(),
        "{cmd} failed: stderr={}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let out2 = Command::new(cli_bin())
        .args([cmd, "--json"])
        .output()
        .expect("run subcommand second with --json");
    assert!(out2.status.success(), "{cmd} --json failed");
    assert_eq!(out1.stdout, out2.stdout, "{cmd} must be byte-exact deterministic");
    serde_json::from_slice(&out1.stdout).expect("parse JSON output")
}

#[test]
fn m21_probe_emits_valid_deterministic_json() {
    let json = run_deterministic_json("m21-probe");
    assert_eq!(json["schema_version"], 1);
    assert_eq!(json["milestone"], "M21");
    assert_eq!(json["all_passed"], true);
    assert_eq!(json["optical_flow"]["wgsl_validated"], true);
    assert_eq!(json["loudness_audit"]["profile"], "atsc_a85_broadcast");
    assert_eq!(json["audio_fft"]["fft_size"], 1_024);
    assert_eq!(json["trim_preview"]["timebase"], "30000/1001");
    assert_eq!(json["proxy_plan"]["proxy_width"], 540);
    assert_eq!(json["proxy_plan"]["proxy_height"], 960);
    assert_eq!(json["proxy_plan"]["relink_top_reason"], "exact_sha256");
}

#[test]
fn individual_m21_subcommands_are_deterministic() {
    let flow = run_deterministic_json("optical-flow");
    assert_eq!(flow["wgsl_validated"], true);
    assert_eq!(flow["output_bytes"], 16 * 16 * 4);
    assert_eq!(flow["scene_cut_fallback"], false);

    let loud = run_deterministic_json("loudness-audit");
    assert_eq!(loud["is_silent"], false);
    assert_eq!(loud["duration_ms"], 2_000);
    assert!(loud["dialogue_gated_lkfs"].as_f64().is_some());

    let fft = run_deterministic_json("audio-fft");
    assert_eq!(fft["is_silent"], false);
    assert!(fft["peak_bass"].as_f64().expect("peak_bass") > 0.0);
    assert!(fft["frame_count"].as_u64().expect("frame_count") > 0);

    let trim = run_deterministic_json("trim-preview");
    assert_eq!(trim["no_overlap"], true);
    assert_eq!(trim["source_bounds_ok"], true);
    assert_eq!(trim["shifted_clip_ids"], serde_json::json!(["c2", "a1"]));

    let proxy = run_deterministic_json("proxy-plan");
    assert_eq!(proxy["is_portrait"], true);
    assert_eq!(proxy["within_ram_budget"], true);
    assert_eq!(proxy["yuv420p_even_aligned"], true);
    assert_eq!(proxy["relink_matched_count"], 1);
    assert_eq!(proxy["relink_top_score"], 1.0);
}

#[test]
fn m21_subcommands_fail_closed_on_unknown_flags() {
    for cmd in [
        "optical-flow",
        "loudness-audit",
        "audio-fft",
        "trim-preview",
        "proxy-plan",
        "m21-probe",
    ] {
        let out = Command::new(cli_bin())
            .args([cmd, "--unknown-flag"])
            .output()
            .expect("run subcommand with invalid flag");
        assert!(
            !out.status.success(),
            "{cmd} must fail closed on unknown flags"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("unknown"),
            "expected stderr containing 'unknown' for {cmd}, got: {stderr}"
        );
    }
}
