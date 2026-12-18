// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for `capstudio-cli bench`.

use std::process::{Command, Output};

use serde_json::Value;

fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_capstudio-cli"))
        .args(args)
        .output()
        .expect("failed to execute compiled capstudio-cli binary")
}

#[test]
fn cli_help_documents_bench_subcommand() {
    let out = run_cli(&["--help"]);
    assert!(out.status.success(), "--help exited non-zero");
    let text = String::from_utf8(out.stdout).expect("help output must be UTF-8");
    assert!(text.contains("bench [--iterations <N>]"));
}

#[test]
fn cli_bench_two_iterations_emits_valid_json_with_all_metrics() {
    let out = run_cli(&["bench", "--iterations", "2"]);
    assert!(
        out.status.success(),
        "bench --iterations 2 failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let report: Value =
        serde_json::from_slice(&out.stdout).expect("bench must emit valid JSON on stdout");
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["iterations"], 2);
    assert!(
        report["total_duration_ms"].as_f64().unwrap_or(0.0) > 0.0,
        "total_duration_ms must be > 0"
    );
    assert_eq!(report["all_passed"], true);

    let metrics = report["metrics"]
        .as_array()
        .expect("metrics must be a JSON array");
    assert_eq!(metrics.len(), 4);

    let expected_names = [
        "timeline_200_clip_tx_undo_redo",
        "interchange_otio_fcpxml_roundtrip",
        "container_mp4_mux_probe_1s",
        "c2pa_ed25519_sign_verify",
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
        assert!(metric["throughput_ops_per_sec"].as_f64().unwrap_or(0.0) > 0.0);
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
    assert!(zero_err.contains("1..=50"));

    let over_out = run_cli(&["bench", "--iterations=99"]);
    assert!(
        !over_out.status.success(),
        "bench --iterations=99 must exit non-zero"
    );
}
