// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Headless Automation CLI (crates/capstudio-cli/src/main.rs)
// Purpose:  Command-line entry point driving CommandBus, ProviderRegistry,
//           MP4 container mux/probe, C2PA 2.5 sign/verify, OTIO/FCPXML 1.11
//           interchange, and deterministic performance benchmarks.
// =============================================================================

#![deny(clippy::all)]

mod bench_cmd;
mod core_cmds;
mod interchange_cmd;
mod m20_cmd;
mod m21_cmd;
mod m22_cmd;
mod m23_cmd;
mod m24_cmd;
mod m25_cmd;
mod m26_cmd;
mod m27_cmd;
mod m28_cmd;
mod m29_cmd;
mod m30_cmd;
mod m31_cmd;
mod m32_cmd;
mod m33_cmd;
mod m34_cmd;
mod m35_cmd;
mod m36_cmd;
mod m37_cmd;
mod m38_cmd;
mod m39_cmd;
mod m40_cmd;
mod qa_cmd;

use std::env;
use std::fmt::Display;
use std::process::ExitCode;

use capstudio_ai_provider::ProviderRegistry;
use capstudio_api::API_SCHEMA_VERSION;
use serde_json::json;

use bench_cmd::run_bench;
use core_cmds::{run_c2pa_sign, run_c2pa_verify, run_demo_tx, run_export_sample, run_probe};
use interchange_cmd::{run_interchange_export, run_interchange_verify};
use m20_cmd::{run_m19_probe, run_m20_probe};
use m21_cmd::{
    run_audio_fft, run_loudness_audit, run_m21_probe, run_optical_flow, run_proxy_plan,
    run_trim_preview,
};
use m22_cmd::{run_edl_export, run_edl_verify, run_m22_probe};
use m23_cmd::{run_caption_audit, run_lut_verify, run_m23_probe};
use m24_cmd::{run_bwf_inspect, run_m24_probe, run_reconform_diff};
use m25_cmd::{run_ale_inspect, run_m25_probe, run_take_comp};
use m26_cmd::{
    run_audio_restore, run_color_wheels, run_imf_validate, run_telea_inpaint, run_tempo_map,
};
use qa_cmd::run_qa_audit;

pub(crate) const CLI_VERSION: &str = env!("CARGO_PKG_VERSION");
pub(crate) const C2PA_REQUIRE_PROD_KEY_ENV_VAR: &str = "CAPSTUDIO_C2PA_REQUIRE_PROD_KEY";

fn emit_result<T: Display, E: Display>(label: &str, res: Result<T, E>) -> ExitCode {
    match res {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{label} failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("info");
    match cmd {
        "-h" | "--help" | "help" => {
            println!(
                "capstudio-cli {CLI_VERSION} (Apache-2.0)\n\
                 Usage: capstudio-cli <subcommand> [args]\n\n\
                 Subcommands:\n\
                   info                                         Emit engine metadata JSON (default)\n\
                   providers                                    List configured AI providers JSON\n\
                   demo-tx                                      Run an atomic timeline transaction + Undo/Redo smoke test\n\
                   export-sample <out.mp4>                      Mux a deterministic 1s AV1+Opus sample MP4 to disk\n\
                   probe <in.mp4>                               Probe an MP4 container's boxes, tracks, and codecs\n\
                   c2pa-sign [--require-prod-key] <in.mp4> <out.mp4> Embed C2PA 2.5 Ed25519 Content Credentials into an MP4\n\
                   c2pa-verify <in.mp4>                         Verify embedded C2PA 2.5 Content Credentials on an MP4\n\
                   interchange-export <otio|fcpxml> <out_path>  Export a deterministic multi-track OTIO or FCPXML 1.11 timeline\n\
                   interchange-verify <otio|fcpxml> <in_path>   Parse and validate an OTIO or FCPXML 1.11 interchange file\n\
                   bench [--iterations <N>]                     Run deterministic capstudio-qa CPU benchmarks (default: 3, range: 1..=500)\n\
                   qa-audit [--json] [--iterations <N>]         Run deterministic QA/budget verification via capstudio-qa\n\
                   m19-probe [--json]                           Run deterministic M19 parity probe (film, assist overlay, smart cache, multiband)\n\
                   m20-probe [--json]                           Run deterministic M20 parity probe (IDT+LUT, compound, binaural, scene-cut, 2.5D)\n\
                   m21-probe [--json]                           Run deterministic M21 parity probe (flow, loudness, FFT, trim, proxy)\n\
                   optical-flow|loudness-audit|audio-fft|trim-preview|proxy-plan [--json]\n\
                   m22-probe [--json]                           Run deterministic M22 parity probe (CDL+RGC, homography, FOA, script, EDL/HDR10+)\n\
                   edl-export <out.edl> | edl-verify <in.edl>   Export or verify CMX 3600 EDL with ASC CDL / M2 speed metadata\n\
                   m23-probe [--json]                           Run deterministic M23 parity probe (sync, LUT+CIE, gyro, dynEQ, captions)\n\
                   lut-verify [--json] [--file <path>]          Parse/verify .cube LUT, WGSL tetrahedral shader, and CIE gamut histogram\n\
                   caption-audit [--json] [--standard <std>]    Audit/auto-fix captions (cea608|cea708|ebu_tt_d|netflix_timed_text)\n\
                   m24-probe | reconform-diff | bwf-inspect     Run M24 parity probe, Myers reconform diff, or BWF/iXML inspect\n\
                   m25-probe | ale-inspect | take-comp [--json] Run M25 parity probe, ALE dailies inspect, or take-lane comping\n\
                   color-wheels|telea-inpaint|audio-restore|tempo-map|imf-validate [--json]\n\
                   bloom-blur-demo|kalman-track-demo|true-peak-limit-demo|markers-chapters-demo|adm-bwf-demo\n\
                   story-blueprint|viral-auto-edit|seo-pack|audiogram-recipe|source-to-video\n\
                   m29-probe..m40-probe                         Run M29-M40 studio parity probes\n\
                   --version                                    Print CLI version\n\
                   --help                                       Print this help message"
            );
            ExitCode::SUCCESS
        }
        "-V" | "--version" | "version" => { println!("capstudio-cli {CLI_VERSION}"); ExitCode::SUCCESS }
        "info" => {
            println!("{}", json!({ "name": "CapStudio", "version": CLI_VERSION, "license": "Apache-2.0", "api_schema_version": API_SCHEMA_VERSION }));
            ExitCode::SUCCESS
        }
        "providers" => emit_result("serialization error", serde_json::to_string_pretty(&ProviderRegistry::with_defaults().list())),
        "demo-tx" => emit_result("demo-tx", run_demo_tx()),
        "export-sample" => match args.get(1) {
            Some(raw_path) => emit_result("export-sample", run_export_sample(raw_path)),
            None => { eprintln!("export-sample requires an output .mp4 path"); ExitCode::FAILURE }
        },
        "probe" => match args.get(1) {
            Some(raw_path) => emit_result("probe", run_probe(raw_path)),
            None => { eprintln!("probe requires an input .mp4 path"); ExitCode::FAILURE }
        },
        "c2pa-sign" => {
            let mut require_prod_key = env::var(C2PA_REQUIRE_PROD_KEY_ENV_VAR)
                .map(|v| v.trim() == "1")
                .unwrap_or(false);
            let mut paths = Vec::new();
            for arg in &args[1..] {
                if arg == "--require-prod-key" {
                    require_prod_key = true;
                } else {
                    paths.push(arg.as_str());
                }
            }
            match paths.as_slice() {
                [raw_in, raw_out] => {
                    emit_result("c2pa-sign", run_c2pa_sign(raw_in, raw_out, require_prod_key))
                }
                _ => {
                    eprintln!("c2pa-sign requires [--require-prod-key] <in.mp4> <out.mp4>");
                    ExitCode::FAILURE
                }
            }
        }
        "c2pa-verify" => match args.get(1) {
            Some(raw_in) => emit_result("c2pa-verify", run_c2pa_verify(raw_in)),
            None => { eprintln!("c2pa-verify requires an input .mp4 path"); ExitCode::FAILURE }
        },
        "interchange-export" => match (args.get(1), args.get(2)) {
            (Some(raw_fmt), Some(raw_out)) => emit_result("interchange-export", run_interchange_export(raw_fmt, raw_out)),
            _ => { eprintln!("interchange-export requires <otio|fcpxml> <out_path>"); ExitCode::FAILURE }
        },
        "interchange-verify" => match (args.get(1), args.get(2)) {
            (Some(raw_fmt), Some(raw_in)) => emit_result("interchange-verify", run_interchange_verify(raw_fmt, raw_in)),
            _ => { eprintln!("interchange-verify requires <otio|fcpxml> <in_path>"); ExitCode::FAILURE }
        },
        "bench" => run_bench(&args[1..]),
        "qa-audit" => run_qa_audit(&args[1..]),
        "m19-probe" => run_m19_probe(&args[1..]),
        "m20-probe" => run_m20_probe(&args[1..]),
        "optical-flow" => run_optical_flow(&args[1..]),
        "loudness-audit" => run_loudness_audit(&args[1..]),
        "audio-fft" => run_audio_fft(&args[1..]),
        "trim-preview" => run_trim_preview(&args[1..]),
        "proxy-plan" => run_proxy_plan(&args[1..]),
        "m21-probe" => run_m21_probe(&args[1..]),
        "m22-probe" => run_m22_probe(&args[1..]),
        "m23-probe" => run_m23_probe(&args[1..]),
        "lut-verify" => run_lut_verify(&args[1..]),
        "caption-audit" => run_caption_audit(&args[1..]),
        "m24-probe" => run_m24_probe(&args[1..]),
        "reconform-diff" => run_reconform_diff(&args[1..]),
        "bwf-inspect" => run_bwf_inspect(&args[1..]),
        "m25-probe" => run_m25_probe(&args[1..]),
        "ale-inspect" => run_ale_inspect(&args[1..]),
        "take-comp" => run_take_comp(&args[1..]),
        "color-wheels" => run_color_wheels(&args[1..]),
        "telea-inpaint" => run_telea_inpaint(&args[1..]),
        "audio-restore" => run_audio_restore(&args[1..]),
        "tempo-map" => run_tempo_map(&args[1..]),
        "imf-validate" => run_imf_validate(&args[1..]),
        "edl-export" => match args.get(1) {
            Some(p) => emit_result("edl-export", run_edl_export(p)),
            None => { eprintln!("edl-export requires an output .edl path"); ExitCode::FAILURE }
        },
        "edl-verify" => match args.get(1) {
            Some(p) => emit_result("edl-verify", run_edl_verify(p)),
            None => { eprintln!("edl-verify requires an input .edl path"); ExitCode::FAILURE }
        },
        other => match m27_cmd::try_run_m27_command(other, &args[1..]).or_else(|| m28_cmd::try_run_m28_command(other, &args[1..])).or_else(|| m29_cmd::try_run_m29_command(other, &args[1..]))
                .or_else(|| m30_cmd::try_run_m30_command(other, &args[1..]))
                .or_else(|| m31_cmd::try_run_m31_command(other, &args[1..]))
                .or_else(|| m32_cmd::try_run_m32_command(other, &args[1..]))
                .or_else(|| m33_cmd::try_run_m33_command(other, &args[1..]))
                .or_else(|| m34_cmd::try_run_m34_command(other, &args[1..]))
                .or_else(|| m35_cmd::try_run_m35_command(other, &args[1..]))
                .or_else(|| m36_cmd::try_run_m36_command(other, &args[1..]))
                .or_else(|| m37_cmd::try_run_m37_command(other, &args[1..]))
                .or_else(|| m38_cmd::try_run_m38_command(other, &args[1..]))
                .or_else(|| m39_cmd::try_run_m39_command(other, &args[1..]))
                .or_else(|| m40_cmd::try_run_m40_command(other, &args[1..])) {
            Some(Ok(())) => ExitCode::SUCCESS,
            Some(Err(err)) => { eprintln!("error: {err}"); ExitCode::FAILURE }
            None => {
                eprintln!(
                    "unknown subcommand '{other}'. expected: info | providers | demo-tx | export-sample | probe | c2pa-sign | c2pa-verify | interchange-export | interchange-verify | bench | qa-audit | m19-probe | m20-probe | optical-flow | loudness-audit | audio-fft | trim-preview | proxy-plan | m21-probe | m22-probe | edl-export | edl-verify | m23-probe | lut-verify | caption-audit | m24-probe | reconform-diff | bwf-inspect | m25-probe | ale-inspect | take-comp | color-wheels | telea-inpaint | audio-restore | tempo-map | imf-validate | bloom-blur-demo | kalman-track-demo | true-peak-limit-demo | markers-chapters-demo | adm-bwf-demo | story-blueprint | viral-auto-edit | seo-pack | audiogram-recipe | source-to-video | m29-probe | m30-probe | m31-probe | m32-probe | m33-probe | m34-probe | m35-probe | m36-probe | m37-probe | m38-probe | m39-probe | m40-probe | --help | --version"
                );
                ExitCode::FAILURE
            }
        },
    }
}

