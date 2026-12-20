// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for `capstudio-cli bench` and `capstudio-cli qa-audit`.

use std::process::{Command, Output};

use serde_json::Value;

fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_capstudio-cli"))
        .args(args)
        .output()
        .expect("failed to execute compiled capstudio-cli binary")
}

#[test]
fn cli_help_documents_bench_and_qa_audit_subcommands() {
    let out = run_cli(&["--help"]);
    assert!(out.status.success(), "--help exited non-zero");
    let text = String::from_utf8(out.stdout).expect("help output must be UTF-8");
    assert!(text.contains("bench [--iterations <N>]"));
    assert!(text.contains("qa-audit [--json] [--iterations <N>]"));
}

#[test]
fn cli_bench_delegates_to_capstudio_qa_and_emits_valid_json() {
    let out = run_cli(&["bench", "--iterations", "2"]);
    assert!(
        out.status.success(),
        "bench --iterations 2 failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let report: Value =
        serde_json::from_slice(&out.stdout).expect("bench must emit valid JSON on stdout");
    assert_eq!(report["schema_version"], 1);
    assert!(
        report["total_duration_ms"].as_f64().unwrap_or(0.0) > 0.0,
        "total_duration_ms must be > 0"
    );
    assert_eq!(report["all_passed"], true);

    let metrics = report["metrics"]
        .as_array()
        .expect("metrics must be a JSON array");
    assert_eq!(metrics.len(), 3);

    let expected_names = [
        "visual_golden_frame_compare",
        "av_sync_flash_beep_analysis",
        "bt709_rgba_to_luma_640x360",
    ];

    for (metric, expected_name) in metrics.iter().zip(expected_names.iter()) {
        assert_eq!(metric["name"], *expected_name);
        assert_eq!(metric["iterations"], 2);
        assert!(metric["total_ms"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(metric["mean_ms"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(metric["min_ms"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(
            metric["max_ms"].as_f64().unwrap_or(0.0) >= metric["min_ms"].as_f64().unwrap_or(0.0)
        );
        assert!(metric["p95_ms"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(
            metric["p95_ms"].as_f64().unwrap_or(0.0) >= metric["min_ms"].as_f64().unwrap_or(0.0)
        );
        assert!(metric["throughput_ops_per_sec"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(metric["budget_ms"].as_f64().unwrap_or(0.0) > 0.0);
        assert_eq!(metric["passed"], true);
    }
}

#[test]
fn cli_bench_rejects_zero_and_out_of_range_iterations() {
    let zero_out = run_cli(&["bench", "--iterations", "0"]);
    assert!(
        !zero_out.status.success(),
        "bench --iterations 0 must exit non-zero"
    );
    let zero_err = String::from_utf8_lossy(&zero_out.stderr);
    assert!(zero_err.contains("1..=500"));

    let over_out = run_cli(&["bench", "--iterations=999"]);
    assert!(
        !over_out.status.success(),
        "bench --iterations=999 must exit non-zero"
    );
}

#[test]
fn cli_qa_audit_json_and_human_modes_succeed() {
    let json_out = run_cli(&["qa-audit", "--json", "--iterations", "1"]);
    assert!(
        json_out.status.success(),
        "qa-audit --json failed: {}",
        String::from_utf8_lossy(&json_out.stderr)
    );

    let report: Value =
        serde_json::from_slice(&json_out.stdout).expect("qa-audit --json must emit valid JSON");
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["all_passed"], true);

    let checks = report["checks"]
        .as_array()
        .expect("checks must be a JSON array");
    assert_eq!(checks.len(), 3);
    let expected_checks = [
        "visual_golden_frame_gate",
        "av_sync_bt1359_gate",
        "bench_budget_gate",
    ];
    for (check, expected_name) in checks.iter().zip(expected_checks.iter()) {
        assert_eq!(check["name"], *expected_name);
        assert_eq!(check["passed"], true);
        assert!(check["summary"].as_str().is_some_and(|s| !s.is_empty()));
    }
    let visual_metrics = &checks[0]["metrics"];
    assert_eq!(visual_metrics["candidate_differs_from_ref"], true);
    assert_eq!(visual_metrics["tamper_gate_detected"], true);

    let bench_metrics = report["benchmark_suite"]["metrics"]
        .as_array()
        .expect("benchmark_suite.metrics must be a JSON array");
    assert_eq!(bench_metrics.len(), 3);

    let human_out = run_cli(&["qa-audit"]);
    assert!(
        human_out.status.success(),
        "qa-audit human mode failed: {}",
        String::from_utf8_lossy(&human_out.stderr)
    );
    let text = String::from_utf8(human_out.stdout).expect("human output must be UTF-8");
    assert!(text.contains("CapStudio QA Audit: PASS"));
    assert!(text.contains("[PASS] visual_golden_frame_gate:"));
    assert!(text.contains("[PASS] av_sync_bt1359_gate:"));
    assert!(text.contains("[PASS] bench_budget_gate:"));
}

#[test]
fn cli_qa_audit_rejects_unknown_flag_and_invalid_iterations() {
    let bad_flag = run_cli(&["qa-audit", "--unknown-flag"]);
    assert!(!bad_flag.status.success());

    let bad_iter = run_cli(&["qa-audit", "--iterations", "0"]);
    assert!(!bad_iter.status.success());
}
