// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Headless Automation CLI
// Module:      crates/capstudio-cli/src/main.rs
// Purpose:     Command-line entry point exercising the exact same CommandBus,
//              ProviderRegistry, and Zero-GPL MP4 container pipeline used by
//              the Flutter UI and MCP server.
// Platforms:   Windows, macOS, Linux
// Invariants:  Zero duplicated business logic; delegates 100% to core crates.
// Inputs:      CLI subcommands (`info`, `providers`, `demo-tx`, `export-sample`,
//              `probe`, `--help`, `--version`).
// Outputs:     Deterministic JSON or usage/version responses on stdout.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]

use std::env;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use capstudio_ai_provider::ProviderRegistry;
use capstudio_api::{
    API_SCHEMA_VERSION, Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind,
};
use capstudio_container::{
    EncodedAudioPacket, EncodedVideoPacket, Mp4ExportConfig, Mp4MediaMuxer, probe_mp4_file,
};
use capstudio_timeline::TimelineEngine;
use serde_json::json;

const CLI_VERSION: &str = env!("CARGO_PKG_VERSION");
const SAMPLE_VIDEO_WIDTH: u16 = 320;
const SAMPLE_VIDEO_HEIGHT: u16 = 180;
const SAMPLE_VIDEO_FRAMES: usize = 30;
const SAMPLE_AUDIO_PACKETS: usize = 50;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("info");
    match cmd {
        "-h" | "--help" | "help" => {
            println!(
                "capstudio-cli {CLI_VERSION} (Apache-2.0)\n\
                 Usage: capstudio-cli <subcommand> [args]\n\n\
                 Subcommands:\n\
                   info                      Emit engine metadata JSON (default)\n\
                   providers                 List configured AI providers JSON\n\
                   demo-tx                   Run an atomic timeline transaction + Undo/Redo smoke test\n\
                   export-sample <out.mp4>   Mux a deterministic 1s AV1+Opus sample MP4 to disk\n\
                   probe <in.mp4>            Probe an MP4 container's boxes, tracks, and codecs\n\
                   --version                 Print CLI version\n\
                   --help                    Print this help message"
            );
            ExitCode::SUCCESS
        }
        "-V" | "--version" | "version" => {
            println!("capstudio-cli {CLI_VERSION}");
            ExitCode::SUCCESS
        }
        "info" => {
            let out = json!({
                "name": "CapStudio",
                "version": CLI_VERSION,
                "license": "Apache-2.0",
                "api_schema_version": API_SCHEMA_VERSION,
            });
            println!("{out}");
            ExitCode::SUCCESS
        }
        "providers" => {
            let registry = ProviderRegistry::with_defaults();
            match serde_json::to_string_pretty(&registry.list()) {
                Ok(s) => {
                    println!("{s}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("serialization error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "demo-tx" => match run_demo_tx() {
            Ok(out) => {
                println!("{out}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("demo-tx failed: {e}");
                ExitCode::FAILURE
            }
        },
        "export-sample" => match args.get(1) {
            Some(raw_path) => match run_export_sample(raw_path) {
                Ok(out) => {
                    println!("{out}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("export-sample failed: {e}");
                    ExitCode::FAILURE
                }
            },
            None => {
                eprintln!("export-sample requires an output .mp4 path");
                ExitCode::FAILURE
            }
        },
        "probe" => match args.get(1) {
            Some(raw_path) => match run_probe(raw_path) {
                Ok(out) => {
                    println!("{out}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("probe failed: {e}");
                    ExitCode::FAILURE
                }
            },
            None => {
                eprintln!("probe requires an input .mp4 path");
                ExitCode::FAILURE
            }
        },
        other => {
            eprintln!(
                "unknown subcommand '{other}'. expected: info | providers | demo-tx | export-sample | probe | --help | --version"
            );
            ExitCode::FAILURE
        }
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
            return Err("output path must end with .mp4".to_string());
        }
    }
    Ok(path)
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
