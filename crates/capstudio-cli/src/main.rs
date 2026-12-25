// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Headless Automation CLI (crates/capstudio-cli/src/main.rs)
// Purpose:  Command-line entry point driving CommandBus, ProviderRegistry,
//           MP4 container mux/probe, C2PA 2.5 sign/verify, OTIO/FCPXML 1.11
//           interchange, and deterministic performance benchmarks.
// =============================================================================

#![deny(clippy::all)]

mod bench_cmd;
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
mod qa_cmd;

use std::env;
use std::fmt::Display;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use capstudio_ai_provider::ProviderRegistry;
use capstudio_api::{
    API_SCHEMA_VERSION, Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind,
};
use capstudio_c2pa::{
    BmffHashAlgorithm, C2paAction, C2paSpecVersion, ContentCredentialsSigner,
    ContentCredentialsVerifier, DigitalSourceType, Ed25519C2paSigner, Ed25519C2paVerifier,
    SignedC2paManifest, SigningRequest, embed_c2pa_uuid_box, extract_c2pa_uuid_box,
};
use capstudio_container::{
    EncodedAudioPacket, EncodedVideoPacket, Mp4ExportConfig, Mp4MediaMuxer, probe_mp4_file,
};
use capstudio_timeline::TimelineEngine;
use serde_json::json;

use bench_cmd::run_bench;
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

const CLI_VERSION: &str = env!("CARGO_PKG_VERSION");
const SAMPLE_VIDEO_WIDTH: u16 = 320;
const SAMPLE_VIDEO_HEIGHT: u16 = 180;
const SAMPLE_VIDEO_FRAMES: usize = 30;
const SAMPLE_AUDIO_PACKETS: usize = 50;
const C2PA_SEED_ENV_VAR: &str = "CAPSTUDIO_C2PA_SEED_HEX";
const C2PA_REQUIRE_PROD_KEY_ENV_VAR: &str = "CAPSTUDIO_C2PA_REQUIRE_PROD_KEY";
const LOCAL_DEV_C2PA_SEED: [u8; 32] = [
    0x43, 0x61, 0x70, 0x53, 0x74, 0x75, 0x64, 0x69, 0x6F, 0x2D, 0x43, 0x32, 0x50, 0x41, 0x2D, 0x32,
    0x35, 0x2D, 0x44, 0x65, 0x76, 0x2D, 0x53, 0x65, 0x65, 0x64, 0x2D, 0x30, 0x30, 0x30, 0x30, 0x31,
];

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
                .or_else(|| m30_cmd::try_run_m30_command(other, &args[1..])) {
            Some(Ok(())) => ExitCode::SUCCESS,
            Some(Err(err)) => { eprintln!("error: {err}"); ExitCode::FAILURE }
            None => {
                eprintln!(
                    "unknown subcommand '{other}'. expected: info | providers | demo-tx | export-sample | probe | c2pa-sign | c2pa-verify | interchange-export | interchange-verify | bench | qa-audit | m19-probe | m20-probe | optical-flow | loudness-audit | audio-fft | trim-preview | proxy-plan | m21-probe | m22-probe | edl-export | edl-verify | m23-probe | lut-verify | caption-audit | m24-probe | reconform-diff | bwf-inspect | m25-probe | ale-inspect | take-comp | color-wheels | telea-inpaint | audio-restore | tempo-map | imf-validate | bloom-blur-demo | kalman-track-demo | true-peak-limit-demo | markers-chapters-demo | adm-bwf-demo | story-blueprint | viral-auto-edit | seo-pack | audiogram-recipe | source-to-video | --help | --version"
                );
                ExitCode::FAILURE
            }
        },
    }
}

fn validate_safe_path(raw: &str, require_mp4_ext: bool) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("path must not be empty".to_string());
    }
    if trimmed.contains('\0') {
        return Err("path must not contain NUL bytes".to_string());
    }
    let path = PathBuf::from(trimmed);
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err("path traversal ('..') is forbidden".to_string());
        }
    }
    if require_mp4_ext {
        let is_mp4 = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("mp4"))
            .unwrap_or(false);
        if !is_mp4 {
            return Err("path must end with .mp4".to_string());
        }
    }
    Ok(path)
}

fn parse_c2pa_seed_from_env(require_prod_key: bool) -> Result<([u8; 32], bool), String> {
    match env::var(C2PA_SEED_ENV_VAR) {
        Ok(raw_hex) => {
            let trimmed = raw_hex.trim();
            if trimmed.len() != 64 || !trimmed.is_ascii() {
                return Err(format!(
                    "{C2PA_SEED_ENV_VAR} must be exactly 64 hex characters (32 bytes)"
                ));
            }
            let bytes = trimmed.as_bytes();
            let mut seed = [0u8; 32];
            for (idx, slot) in seed.iter_mut().enumerate() {
                let pair = std::str::from_utf8(&bytes[idx * 2..idx * 2 + 2])
                    .map_err(|_| format!("{C2PA_SEED_ENV_VAR} contains invalid UTF-8"))?;
                *slot = u8::from_str_radix(pair, 16)
                    .map_err(|_| format!("{C2PA_SEED_ENV_VAR} contains non-hex characters"))?;
            }
            Ok((seed, false))
        }
        Err(env::VarError::NotPresent) if require_prod_key => Err(format!(
            "{C2PA_SEED_ENV_VAR} must be set when --require-prod-key or {C2PA_REQUIRE_PROD_KEY_ENV_VAR}=1 is enabled"
        )),
        Err(env::VarError::NotPresent) => Ok((LOCAL_DEV_C2PA_SEED, true)),
        Err(env::VarError::NotUnicode(_)) => {
            Err(format!("{C2PA_SEED_ENV_VAR} must be valid UTF-8 hex"))
        }
    }
}

fn current_utc_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    // Howard Hinnant civil-from-days algorithm (UTC Gregorian calendar).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn run_c2pa_sign(
    raw_in: &str,
    raw_out: &str,
    require_prod_key: bool,
) -> Result<serde_json::Value, String> {
    let in_path = validate_safe_path(raw_in, true)?;
    let out_path = validate_safe_path(raw_out, true)?;
    if in_path == out_path {
        return Err("input and output paths must be distinct".to_string());
    }

    let mp4_bytes =
        fs::read(&in_path).map_err(|e| format!("failed to read {}: {e}", in_path.display()))?;
    let (seed, ephemeral_dev_key) = parse_c2pa_seed_from_env(require_prod_key)?;
    if ephemeral_dev_key {
        eprintln!(
            "[capstudio-cli] WARNING: using static development C2PA key; set CAPSTUDIO_C2PA_SEED_HEX for production signing."
        );
    }
    let signer = Ed25519C2paSigner::from_seed(seed);
    let generator = format!("CapStudio {CLI_VERSION}");

    let request = SigningRequest {
        spec_version: C2paSpecVersion::V2_5,
        claim_generator: generator.clone(),
        instance_id: format!("urn:capstudio:c2pa:cli:v1:{}", mp4_bytes.len()),
        created_at_utc: current_utc_rfc3339(),
        actions: vec![C2paAction {
            action: "c2pa.created".to_owned(),
            software_agent: generator,
            digital_source_type: DigitalSourceType::AlgorithmicMedia,
        }],
        hash_alg: BmffHashAlgorithm::Sha256,
        ai_training_opt_out: true,
    };

    let manifest = signer
        .sign_bmff(&mp4_bytes, &request)
        .map_err(|e| e.to_string())?;
    let manifest_bytes = serde_json::to_vec(&manifest).map_err(|e| e.to_string())?;
    let signed_mp4 =
        embed_c2pa_uuid_box(&mp4_bytes, &manifest_bytes).map_err(|e| e.to_string())?;

    fs::write(&out_path, &signed_mp4)
        .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;

    Ok(json!({
        "input_path": in_path.to_string_lossy(),
        "output_path": out_path.to_string_lossy(),
        "bytes_written": signed_mp4.len(),
        "spec_version": "2.5",
        "signature_alg": manifest.signature_alg,
        "public_key_hex": manifest.public_key_hex,
        "ephemeral_dev_key": ephemeral_dev_key,
        "ai_training_opt_out": true,
    }))
}

fn run_c2pa_verify(raw_in: &str) -> Result<String, String> {
    let in_path = validate_safe_path(raw_in, false)?;
    let mp4_bytes =
        fs::read(&in_path).map_err(|e| format!("failed to read {}: {e}", in_path.display()))?;
    let manifest_bytes = extract_c2pa_uuid_box(&mp4_bytes)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no C2PA Content Credentials uuid box found in MP4".to_string())?;
    let manifest: SignedC2paManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("invalid C2PA manifest JSON: {e}"))?;
    let report = Ed25519C2paVerifier
        .verify_bmff(&mp4_bytes, &manifest)
        .map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

fn run_export_sample(raw_path: &str) -> Result<serde_json::Value, String> {
    let path = validate_safe_path(raw_path, true)?;
    let config = Mp4ExportConfig {
        width: SAMPLE_VIDEO_WIDTH,
        height: SAMPLE_VIDEO_HEIGHT,
        video_timescale: 90_000,
        audio_sample_rate: 48_000,
        audio_channels: 2,
        expected_video_samples: SAMPLE_VIDEO_FRAMES,
        expected_audio_samples: SAMPLE_AUDIO_PACKETS,
    };
    let mut muxer = Mp4MediaMuxer::new(config).map_err(|e| e.to_string())?;

    for idx in 0..SAMPLE_VIDEO_FRAMES {
        let mut payload = vec![0x12u8, 0x00, 0x0A, 0x0A, 0x00, 0x00, 0x00, 0x02];
        payload.extend_from_slice(&(idx as u32).to_be_bytes());
        muxer
            .push_video_packet(&EncodedVideoPacket {
                duration_ticks: 3_000,
                keyframe: idx % 15 == 0,
                payload,
            })
            .map_err(|e| e.to_string())?;
    }

    for idx in 0..SAMPLE_AUDIO_PACKETS {
        let mut payload = vec![0xF8u8, 0xFF, 0xFE, 0x00];
        payload.extend_from_slice(&(idx as u16).to_be_bytes());
        muxer
            .push_audio_packet(&EncodedAudioPacket {
                duration_ticks: 960,
                payload,
            })
            .map_err(|e| e.to_string())?;
    }

    let bytes_written = muxer
        .finalize_to_file(Path::new(&path))
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "output_path": path.to_string_lossy(),
        "bytes_written": bytes_written,
        "video_frames": SAMPLE_VIDEO_FRAMES,
        "audio_packets": SAMPLE_AUDIO_PACKETS,
        "width": SAMPLE_VIDEO_WIDTH,
        "height": SAMPLE_VIDEO_HEIGHT,
        "video_codec": "av01",
        "audio_codec": "Opus",
    }))
}

fn run_probe(raw_path: &str) -> Result<String, String> {
    let path = validate_safe_path(raw_path, false)?;
    let summary = probe_mp4_file(&path).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())
}

fn run_demo_tx() -> Result<serde_json::Value, capstudio_api::ApiError> {
    let mut engine = TimelineEngine::new();
    engine.execute(TimelineCommand::AddTrack(Track {
        id: "v1".into(),
        name: "Video 1".into(),
        kind: TrackKind::Video,
    }))?;
    engine.execute(TimelineCommand::BeginGroup {
        label: "AI rough cut".into(),
    })?;
    engine.execute(TimelineCommand::AddClip(Clip {
        id: "clip-1".into(),
        track_id: "v1".into(),
        asset_ref: "media://scene1.mp4".into(),
        start: RationalTime::ZERO,
        duration: RationalTime::from_frames(300, 30_000, 1_001)?,
        source_in: RationalTime::ZERO,
    }))?;
    let committed = engine.execute(TimelineCommand::CommitGroup)?;
    let undone = engine.execute(TimelineCommand::Undo)?;
    let redone = engine.execute(TimelineCommand::Redo)?;
    Ok(json!({
        "committed_rev": committed.revision,
        "undone_rev": undone.revision,
        "redone_rev": redone.revision,
        "clip_count": engine.snapshot().clips.len(),
    }))
}
