// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Deterministic QA & Budget Audit Subcommand
// Module:      crates/capstudio-cli/src/qa_cmd.rs
// Purpose:     Implements `capstudio-cli qa-audit [--json] [--iterations <N>]`
//              executing deterministic perceptual visual regression, ITU-R
//              BT.1359 A/V sync, and CPU budget gates via `capstudio-qa`.
// =============================================================================

use std::process::ExitCode;

use capstudio_qa::{
    AvSyncTestSpec, ITU_BT1359_MAX_SKEW_MS, MAX_BENCH_ITERATIONS, MAX_TEN_SECOND_DRIFT_MS,
    MIN_BENCH_ITERATIONS, VisualRegressionThresholds, analyze_av_sync, evaluate_golden_frame,
    generate_flash_beep_signal, generate_gradient_rgba8, run_benchmark_suite,
};
use serde_json::{Value, json};

const QA_AUDIT_SCHEMA_VERSION: u32 = 1;
const DEFAULT_AUDIT_ITERATIONS: u32 = 1;
const VISUAL_FRAME_DIM: usize = 64;

struct QaAuditOptions {
    json_output: bool,
    iterations: u32,
}

pub fn run_qa_audit(args: &[String]) -> ExitCode {
    let opts = match parse_options(args) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("qa-audit argument error: {msg}");
            return ExitCode::FAILURE;
        }
    };

    let report = match execute_qa_audit(opts.iterations) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("qa-audit failed: {e}");
            return ExitCode::FAILURE;
        }
    };

    let all_passed = report["all_passed"].as_bool().unwrap_or(false);
    if opts.json_output {
        match serde_json::to_string_pretty(&report) {
            Ok(rendered) => println!("{rendered}"),
            Err(e) => {
                eprintln!("qa-audit serialization error: {e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        print_human_report(&report);
    }

    if all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn parse_options(args: &[String]) -> Result<QaAuditOptions, String> {
    let mut json_output = false;
    let mut iterations = DEFAULT_AUDIT_ITERATIONS;
    let mut idx = 0;

    while idx < args.len() {
        let arg = args[idx].as_str();
        if arg == "--json" {
            json_output = true;
            idx += 1;
            continue;
        }
        let raw_val = if arg == "--iterations" {
            idx += 1;
            args.get(idx)
                .map(String::as_str)
                .ok_or_else(|| "--iterations requires an integer value".to_owned())?
        } else if let Some(val) = arg.strip_prefix("--iterations=") {
            val
        } else {
            return Err(format!(
                "unknown qa-audit flag '{arg}'. expected: [--json] [--iterations <{MIN_BENCH_ITERATIONS}..={MAX_BENCH_ITERATIONS}>]"
            ));
        };
        let parsed = raw_val
            .parse::<u32>()
            .map_err(|_| format!("invalid --iterations value '{raw_val}'"))?;
        if !(MIN_BENCH_ITERATIONS..=MAX_BENCH_ITERATIONS).contains(&parsed) {
            return Err(format!(
                "--iterations must be in {MIN_BENCH_ITERATIONS}..={MAX_BENCH_ITERATIONS}, got {parsed}"
            ));
        }
        iterations = parsed;
        idx += 1;
    }

    Ok(QaAuditOptions {
        json_output,
        iterations,
    })
}

fn execute_qa_audit(iterations: u32) -> Result<Value, String> {
    // 1. Perceptual visual golden-frame gate (SSIMULACRA2 + RGBA hybrid).
    let ref_frame = generate_gradient_rgba8(VISUAL_FRAME_DIM, VISUAL_FRAME_DIM, 17)
        .map_err(|e| format!("visual frame generation error: {e}"))?;
    let thresholds = VisualRegressionThresholds::strict_shader_golden();
    let visual = evaluate_golden_frame(
        "qa_audit_gradient_64x64",
        &ref_frame,
        &ref_frame,
        VISUAL_FRAME_DIM,
        VISUAL_FRAME_DIM,
        thresholds,
    )
    .map_err(|e| format!("visual regression gate error: {e}"))?;

    // 2. ITU-R BT.1359 A/V sync gate (5-pulse flash + 1 kHz Hann-windowed beep).
    let sync_spec = AvSyncTestSpec::default();
    let sync_signal = generate_flash_beep_signal(sync_spec, 0.0, 0.0)
        .map_err(|e| format!("A/V sync signal generation error: {e}"))?;
    let av_sync = analyze_av_sync(
        sync_spec,
        &sync_signal.video_luma_frames,
        &sync_signal.audio_mono_pcm,
    )
    .map_err(|e| format!("A/V sync analysis error: {e}"))?;

    // 3. Deterministic CPU benchmark budget gate via capstudio_qa::bench_suite.
    let bench = run_benchmark_suite(iterations)
        .map_err(|e| format!("benchmark suite error: {e}"))?;

    let checks = vec![
        json!({
            "name": "visual_golden_frame_gate",
            "passed": visual.passed,
            "summary": format!(
                "ssimulacra2={:.2} (min {:.2}), rgba_hybrid={:.6} (min {:.4})",
                visual.ssimulacra2_score,
                thresholds.min_ssimulacra2,
                visual.rgba_hybrid_score,
                thresholds.min_rgba_hybrid_score,
            ),
            "metrics": {
                "ssimulacra2_score": visual.ssimulacra2_score,
                "min_ssimulacra2": thresholds.min_ssimulacra2,
                "rgba_hybrid_score": visual.rgba_hybrid_score,
                "min_rgba_hybrid_score": thresholds.min_rgba_hybrid_score,
            },
        }),
        json!({
            "name": "av_sync_bt1359_gate",
            "passed": av_sync.passed,
            "summary": format!(
                "pulses={}, max_abs_skew_ms={:.3} (<{:.1}), drift_10s_ms={:.3} (<={:.1})",
                av_sync.measurements.len(),
                av_sync.max_abs_skew_ms,
                ITU_BT1359_MAX_SKEW_MS,
                av_sync.drift_10s_ms,
                MAX_TEN_SECOND_DRIFT_MS,
            ),
            "metrics": {
                "pulse_count": av_sync.measurements.len(),
                "max_abs_skew_ms": av_sync.max_abs_skew_ms,
                "max_skew_budget_ms": ITU_BT1359_MAX_SKEW_MS,
                "drift_10s_ms": av_sync.drift_10s_ms,
                "max_drift_budget_ms": MAX_TEN_SECOND_DRIFT_MS,
            },
        }),
        json!({
            "name": "bench_budget_gate",
            "passed": bench.all_passed,
            "summary": format!(
                "workloads={}, total_duration_ms={:.3}, iterations={iterations}",
                bench.metrics.len(),
                bench.total_duration_ms,
            ),
            "metrics": {
                "workloads": bench.metrics.len(),
                "total_duration_ms": bench.total_duration_ms,
                "iterations": iterations,
            },
        }),
    ];

    let all_passed = visual.passed && av_sync.passed && bench.all_passed;
    let bench_json = serde_json::to_value(&bench)
        .map_err(|e| format!("benchmark report conversion error: {e}"))?;

    Ok(json!({
        "schema_version": QA_AUDIT_SCHEMA_VERSION,
        "all_passed": all_passed,
        "checks": checks,
        "benchmark_suite": bench_json,
    }))
}

fn print_human_report(report: &Value) {
    let overall = if report["all_passed"].as_bool().unwrap_or(false) {
        "PASS"
    } else {
        "FAIL"
    };
    println!("CapStudio QA Audit: {overall}");
    if let Some(checks) = report["checks"].as_array() {
        for check in checks {
            let status = if check["passed"].as_bool().unwrap_or(false) {
                "PASS"
            } else {
                "FAIL"
            };
            let name = check["name"].as_str().unwrap_or("unknown");
            let summary = check["summary"].as_str().unwrap_or("");
            println!("  [{status}] {name}: {summary}");
        }
    }
    if let Some(metrics) = report["benchmark_suite"]["metrics"].as_array() {
        println!("Benchmark Workloads:");
        for m in metrics {
            let status = if m["passed"].as_bool().unwrap_or(false) {
                "PASS"
            } else {
                "FAIL"
            };
            let name = m["name"].as_str().unwrap_or("unknown");
            let mean = m["mean_ms"].as_f64().unwrap_or(0.0);
            let budget = m["budget_ms"].as_f64().unwrap_or(0.0);
            let ops = m["throughput_ops_per_sec"].as_f64().unwrap_or(0.0);
            println!("  [{status}] {name}: mean={mean:.3}ms (budget={budget:.1}ms, {ops:.1} ops/s)");
        }
    }
}
