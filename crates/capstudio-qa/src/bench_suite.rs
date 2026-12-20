// SPDX-License-Identifier: Apache-2.0

//! Deterministic CPU micro-benchmark suite for CapStudio QA pipelines.
//!
//! Measures real wall-clock timings (`std::time::Instant`) across three core workloads:
//! 1. Perceptual visual golden-frame comparison (`ssimulacra2` + `rgba_hybrid_compare`)
//! 2. Synthetic flash + 1 kHz Hann-windowed beep A/V sync synthesis and cross-correlation
//! 3. Pure-Rust BT.709 `RGBA8 -> Luma8` pixel throughput kernel on a `640x360` frame

use std::fmt::Write as _;
use std::hint::black_box;
use std::time::Instant;

use capstudio_shaders::TransitionKind;
use serde::{Deserialize, Serialize};

use crate::av_sync::{AvSyncTestSpec, analyze_av_sync, generate_flash_beep_signal};
use crate::error::{QaError, QaResult};
use crate::visual::{
    VisualRegressionThresholds, evaluate_golden_frame, generate_gradient_rgba8,
    render_transition_golden_rgba8,
};

/// Schema version for serialized [`BenchmarkSuiteReport`] payloads.
pub const BENCHMARK_SCHEMA_VERSION: u32 = 1;

/// Minimum allowed iteration count per benchmark workload.
pub const MIN_BENCH_ITERATIONS: u32 = 1;

/// Maximum allowed iteration count per benchmark workload.
pub const MAX_BENCH_ITERATIONS: u32 = 500;

const VISUAL_BENCH_WIDTH: usize = 64;
const VISUAL_BENCH_HEIGHT: usize = 64;
const LUMA_BENCH_WIDTH: usize = 640;
const LUMA_BENCH_HEIGHT: usize = 360;

const VISUAL_BUDGET_MS: f64 = 2_000.0;
const AV_SYNC_BUDGET_MS: f64 = 5_000.0;
const LUMA_BUDGET_MS: f64 = 500.0;

/// Timing and throughput statistics for a single deterministic benchmark workload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchMetric {
    /// Stable identifier for the benchmark workload.
    pub name: String,
    /// Number of timed iterations executed.
    pub iterations: u32,
    /// Total accumulated wall-clock time across all iterations in milliseconds.
    pub total_ms: f64,
    /// Arithmetic mean duration per iteration in milliseconds.
    pub mean_ms: f64,
    /// Fastest single-iteration duration in milliseconds.
    pub min_ms: f64,
    /// Slowest single-iteration duration in milliseconds.
    pub max_ms: f64,
    /// 95th-percentile single-iteration duration in milliseconds.
    pub p95_ms: f64,
    /// Sustained throughput in completed iterations per second.
    pub throughput_ops_per_sec: f64,
    /// Mean-duration performance budget in milliseconds.
    pub budget_ms: f64,
    /// True iff `mean_ms <= budget_ms`.
    pub passed: bool,
}

/// Aggregate report emitted by [`run_benchmark_suite`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkSuiteReport {
    /// Report schema version (`BENCHMARK_SCHEMA_VERSION`).
    pub schema_version: u32,
    /// Total wall-clock duration of the entire benchmark suite in milliseconds.
    pub total_duration_ms: f64,
    /// True iff every benchmark metric met its performance budget.
    pub all_passed: bool,
    /// Per-workload timing and throughput metrics.
    pub metrics: Vec<BenchMetric>,
}

impl BenchmarkSuiteReport {
    /// Serializes the report into a deterministic, valid JSON string without extra crates.
    pub fn to_json_string(&self) -> String {
        let mut out = String::with_capacity(512);
        let _ = write!(
            out,
            "{{\"schema_version\":{},\"total_duration_ms\":{:.6},\"all_passed\":{},\"metrics\":[",
            self.schema_version, self.total_duration_ms, self.all_passed
        );
        for (idx, m) in self.metrics.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str("{\"name\":\"");
            push_json_escaped(&mut out, &m.name);
            let _ = write!(
                out,
                "\",\"iterations\":{},\"total_ms\":{:.6},\"mean_ms\":{:.6},\
                 \"min_ms\":{:.6},\"max_ms\":{:.6},\"p95_ms\":{:.6},\"throughput_ops_per_sec\":{:.6},\
                 \"budget_ms\":{:.6},\"passed\":{}}}",
                m.iterations,
                m.total_ms,
                m.mean_ms,
                m.min_ms,
                m.max_ms,
                m.p95_ms,
                m.throughput_ops_per_sec,
                m.budget_ms,
                m.passed
            );
        }
        out.push_str("]}");
        out
    }
}

fn push_json_escaped(out: &mut String, input: &str) {
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
}

/// Converts an `RGBA8` pixel buffer into BT.709 8-bit luma (`Y = 0.2126 R + 0.7152 G + 0.0722 B`).
///
/// Uses fixed-point integer arithmetic (`(54*R + 183*G + 19*B + 128) >> 8`) for deterministic,
/// platform-independent output across x86_64 and ARM64 CPUs.
pub fn convert_rgba8_to_bt709_luma(rgba: &[u8]) -> QaResult<Vec<u8>> {
    if !rgba.len().is_multiple_of(4) {
        return Err(QaError::BufferLengthMismatch {
            expected: rgba.len() + (4 - (rgba.len() % 4)),
            actual: rgba.len(),
        });
    }
    let mut luma = vec![0u8; rgba.len() / 4];
    convert_rgba8_to_bt709_luma_into(rgba, &mut luma);
    Ok(luma)
}

fn convert_rgba8_to_bt709_luma_into(rgba: &[u8], out_luma: &mut [u8]) {
    for (px, dst) in rgba.as_chunks::<4>().0.iter().zip(out_luma.iter_mut()) {
        let r = u32::from(px[0]);
        let g = u32::from(px[1]);
        let b = u32::from(px[2]);
        // BT.709 luma weights scaled by 256: 0.2126*256=54.4, 0.7152*256=183.1, 0.0722*256=18.5
        *dst = ((54 * r + 183 * g + 19 * b + 128) >> 8) as u8;
    }
}

fn run_timed_bench<F>(
    name: &str,
    iterations: u32,
    budget_ms: f64,
    mut workload: F,
) -> QaResult<BenchMetric>
where
    F: FnMut(u32) -> QaResult<()>,
{
    // Execute one unmeasured warmup iteration to stabilize caches before timing.
    workload(0)?;

    let mut total_ms = 0.0_f64;
    let mut min_ms = f64::INFINITY;
    let mut max_ms = 0.0_f64;
    let mut samples_ms = Vec::with_capacity(iterations as usize);

    for iter in 0..iterations {
        let start = Instant::now();
        workload(iter)?;
        let elapsed_ms = start.elapsed().as_secs_f64() * 1_000.0;
        samples_ms.push(elapsed_ms);
        total_ms += elapsed_ms;
        if elapsed_ms < min_ms {
            min_ms = elapsed_ms;
        }
        if elapsed_ms > max_ms {
            max_ms = elapsed_ms;
        }
    }

    samples_ms.sort_by(f64::total_cmp);
    let p95_idx = ((samples_ms.len() as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(samples_ms.len().saturating_sub(1));
    let p95_ms = samples_ms.get(p95_idx).copied().unwrap_or(0.0);

    let iters_f64 = f64::from(iterations);
    let mean_ms = total_ms / iters_f64;
    let throughput_ops_per_sec = if total_ms > 0.0 {
        iters_f64 / (total_ms / 1_000.0)
    } else {
        0.0
    };

    Ok(BenchMetric {
        name: name.to_owned(),
        iterations,
        total_ms,
        mean_ms,
        min_ms,
        max_ms,
        p95_ms,
        throughput_ops_per_sec,
        budget_ms,
        passed: mean_ms <= budget_ms,
    })
}

/// Runs the deterministic CapStudio QA CPU benchmark suite for `iterations` (`1..=500`) rounds.
///
/// Fails closed with [`QaError::InvalidThreshold`] when `iterations == 0` or `iterations > 500`.
pub fn run_benchmark_suite(iterations: u32) -> QaResult<BenchmarkSuiteReport> {
    if !(MIN_BENCH_ITERATIONS..=MAX_BENCH_ITERATIONS).contains(&iterations) {
        return Err(QaError::InvalidThreshold {
            field: "iterations",
            reason: format!(
                "must be in {MIN_BENCH_ITERATIONS}..={MAX_BENCH_ITERATIONS}, got {iterations}"
            ),
        });
    }

    let suite_start = Instant::now();

    // Benchmark 1: Visual golden-frame comparison (SSIMULACRA2 + RGBA hybrid compare).
    let ref_frame = render_transition_golden_rgba8(
        TransitionKind::Crossfade,
        0.5,
        VISUAL_BENCH_WIDTH,
        VISUAL_BENCH_HEIGHT,
    )?;
    let cand_frame = ref_frame.clone();
    let thresholds = VisualRegressionThresholds::strict_shader_golden();
    let visual_metric = run_timed_bench(
        "visual_golden_frame_compare",
        iterations,
        VISUAL_BUDGET_MS,
        |_| {
            let report = evaluate_golden_frame(
                "bench_crossfade_64x64",
                &ref_frame,
                &cand_frame,
                VISUAL_BENCH_WIDTH,
                VISUAL_BENCH_HEIGHT,
                thresholds,
            )?;
            if !report.passed {
                return Err(QaError::PerceptualMetric(
                    "deterministic golden frame benchmark unexpectedly failed".to_owned(),
                ));
            }
            black_box(report.ssimulacra2_score + report.rgba_hybrid_score);
            Ok(())
        },
    )?;

    // Benchmark 2: Synthetic flash + 1 kHz beep generation & quadrature cross-correlation.
    let sync_spec = AvSyncTestSpec {
        duration_secs: 4.0,
        pulse_count: 3,
        ..AvSyncTestSpec::default()
    };
    let av_sync_metric = run_timed_bench(
        "av_sync_flash_beep_analysis",
        iterations,
        AV_SYNC_BUDGET_MS,
        |_| {
            let signal = generate_flash_beep_signal(sync_spec, 0.0, 0.0)?;
            let report = analyze_av_sync(
                sync_spec,
                &signal.video_luma_frames,
                &signal.audio_mono_pcm,
            )?;
            if !report.passed {
                return Err(QaError::InvalidSyncSpec(
                    "deterministic A/V sync benchmark unexpectedly failed".to_owned(),
                ));
            }
            black_box(report.max_abs_skew_ms);
            Ok(())
        },
    )?;

    // Benchmark 3: Pure-Rust deterministic BT.709 RGBA8 -> Luma8 kernel on 640x360 frame.
    let luma_input = generate_gradient_rgba8(LUMA_BENCH_WIDTH, LUMA_BENCH_HEIGHT, 17)?;
    let mut luma_buf = vec![0u8; LUMA_BENCH_WIDTH * LUMA_BENCH_HEIGHT];
    let luma_metric = run_timed_bench(
        "bt709_rgba_to_luma_640x360",
        iterations,
        LUMA_BUDGET_MS,
        |_| {
            convert_rgba8_to_bt709_luma_into(&luma_input, &mut luma_buf);
            let checksum: u64 = luma_buf.iter().map(|&v| u64::from(v)).sum();
            black_box(checksum);
            Ok(())
        },
    )?;

    let metrics = vec![visual_metric, av_sync_metric, luma_metric];
    let all_passed = metrics.iter().all(|m| m.passed);
    let total_duration_ms = suite_start.elapsed().as_secs_f64() * 1_000.0;

    Ok(BenchmarkSuiteReport {
        schema_version: BENCHMARK_SCHEMA_VERSION,
        total_duration_ms,
        all_passed,
        metrics,
    })
}
