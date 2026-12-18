// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for the deterministic CapStudio QA benchmark suite.

use capstudio_qa::{
    BENCHMARK_SCHEMA_VERSION, BenchMetric, BenchmarkSuiteReport, MAX_BENCH_ITERATIONS, QaError,
    convert_rgba8_to_bt709_luma, run_benchmark_suite,
};
use serde::{Deserialize, Serialize};

fn assert_serde_traits<T: Serialize + for<'de> Deserialize<'de>>() {}

#[test]
fn benchmark_suite_executes_real_workloads_and_emits_json() {
    assert_serde_traits::<BenchMetric>();
    assert_serde_traits::<BenchmarkSuiteReport>();

    let report = run_benchmark_suite(3).expect("benchmark suite with 3 iterations must succeed");
    assert_eq!(report.schema_version, BENCHMARK_SCHEMA_VERSION);
    assert!(report.total_duration_ms > 0.0, "total_duration_ms must be > 0");
    assert!(report.all_passed, "all benchmarks should meet budget: {report:?}");
    assert_eq!(report.metrics.len(), 3);

    let expected_names = [
        "visual_golden_frame_compare",
        "av_sync_flash_beep_analysis",
        "bt709_rgba_to_luma_640x360",
    ];

    for (metric, expected_name) in report.metrics.iter().zip(expected_names.iter()) {
        assert_eq!(metric.name, *expected_name);
        assert_eq!(metric.iterations, 3);
        assert!(metric.total_ms > 0.0, "{} total_ms must be > 0", metric.name);
        assert!(metric.mean_ms > 0.0, "{} mean_ms must be > 0", metric.name);
        assert!(metric.min_ms > 0.0, "{} min_ms must be > 0", metric.name);
        assert!(
            metric.max_ms >= metric.min_ms,
            "{} max_ms ({}) must be >= min_ms ({})",
            metric.name,
            metric.max_ms,
            metric.min_ms
        );
        assert!(
            metric.throughput_ops_per_sec > 0.0,
            "{} throughput must be > 0",
            metric.name
        );
        assert!(metric.budget_ms > 0.0);
        assert!(metric.passed, "{} exceeded budget", metric.name);
    }

    let json = report.to_json_string();
    assert!(json.starts_with('{') && json.ends_with('}'));
    assert!(json.contains("\"schema_version\":1"));
    assert!(json.contains("\"all_passed\":true"));
    assert!(json.contains("\"visual_golden_frame_compare\""));
    assert!(json.contains("\"av_sync_flash_beep_analysis\""));
    assert!(json.contains("\"bt709_rgba_to_luma_640x360\""));
    assert!(json.contains("\"throughput_ops_per_sec\":"));
}

#[test]
fn benchmark_suite_rejects_zero_and_out_of_range_iterations() {
    let err_zero = run_benchmark_suite(0).expect_err("iterations=0 must fail closed");
    assert!(matches!(
        err_zero,
        QaError::InvalidThreshold {
            field: "iterations",
            ..
        }
    ));

    let err_large = run_benchmark_suite(9999).expect_err("iterations=9999 must fail closed");
    assert!(matches!(
        err_large,
        QaError::InvalidThreshold {
            field: "iterations",
            ..
        }
    ));

    let err_over_cap = run_benchmark_suite(MAX_BENCH_ITERATIONS + 1)
        .expect_err("iterations above MAX_BENCH_ITERATIONS must fail closed");
    assert!(matches!(
        err_over_cap,
        QaError::InvalidThreshold {
            field: "iterations",
            ..
        }
    ));
}

#[test]
fn bt709_luma_kernel_matches_reference_weights_and_rejects_unaligned_input() {
    // Pure white -> 255, pure black -> 0, pure green -> ~183
    let rgba = [255, 255, 255, 255, 0, 0, 0, 255, 0, 255, 0, 255];
    let luma = convert_rgba8_to_bt709_luma(&rgba).expect("valid RGBA buffer");
    assert_eq!(luma.len(), 3);
    assert_eq!(luma[0], 255);
    assert_eq!(luma[1], 0);
    assert!((i16::from(luma[2]) - 183).abs() <= 1);

    let err = convert_rgba8_to_bt709_luma(&[1, 2, 3]).expect_err("non-multiple-of-4 must fail");
    assert!(matches!(err, QaError::BufferLengthMismatch { .. }));
}
