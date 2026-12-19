// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Deterministic CLI Performance Benchmark Subcommand
// Module:      crates/capstudio-cli/src/bench_cmd.rs
// Purpose:     Implements `capstudio-cli bench [--iterations <N>]` by delegating
//              directly to `capstudio_qa::bench_suite::run_benchmark_suite`.
// =============================================================================

use std::process::ExitCode;

use capstudio_qa::bench_suite::{
    MAX_BENCH_ITERATIONS, MIN_BENCH_ITERATIONS, run_benchmark_suite,
};

const DEFAULT_ITERATIONS: u32 = 3;

pub fn run_bench(args: &[String]) -> ExitCode {
    let iterations = match parse_iterations(args) {
        Ok(n) => n,
        Err(msg) => {
            eprintln!("bench argument error: {msg}");
            return ExitCode::FAILURE;
        }
    };

    let report = match run_benchmark_suite(iterations) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("bench failed: {e}");
            return ExitCode::FAILURE;
        }
    };

    match serde_json::to_string_pretty(&report) {
        Ok(rendered) => {
            println!("{rendered}");
            if report.all_passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("bench serialization error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn parse_iterations(args: &[String]) -> Result<u32, String> {
    let mut iterations = DEFAULT_ITERATIONS;
    let mut idx = 0;
    while idx < args.len() {
        let arg = args[idx].as_str();
        let raw_val = if arg == "--iterations" {
            idx += 1;
            args.get(idx)
                .map(String::as_str)
                .ok_or_else(|| "--iterations requires an integer value".to_owned())?
        } else if let Some(val) = arg.strip_prefix("--iterations=") {
            val
        } else if arg == "--json" {
            // JSON is always emitted; accept flag for CLI consistency.
            idx += 1;
            continue;
        } else {
            return Err(format!(
                "unknown bench flag '{arg}'. expected: --iterations <{MIN_BENCH_ITERATIONS}..={MAX_BENCH_ITERATIONS}> [--json]"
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
    Ok(iterations)
}
