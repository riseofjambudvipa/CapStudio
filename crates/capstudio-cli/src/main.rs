// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Headless Automation CLI
// Module:      crates/capstudio-cli/src/main.rs
// Purpose:     Command-line entry point exercising the exact same CommandBus
//              and ProviderRegistry used by the Flutter UI and MCP server.
// Platforms:   Windows, macOS, Linux
// Invariants:  Zero duplicated business logic; delegates 100% to core crates.
// Inputs:      CLI subcommands (`info`, `providers`, `demo-tx`, `--help`, `--version`).
// Outputs:     Deterministic JSON or usage/version responses on stdout.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]

use std::env;
use std::process::ExitCode;

use capstudio_ai_provider::ProviderRegistry;
use capstudio_api::{
    API_SCHEMA_VERSION, Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind,
};
use capstudio_timeline::TimelineEngine;
use serde_json::json;

const CLI_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let arg = env::args().nth(1).unwrap_or_else(|| "info".into());
    match arg.as_str() {
        "-h" | "--help" | "help" => {
            println!(
                "capstudio-cli {CLI_VERSION} (Apache-2.0)\n\
                 Usage: capstudio-cli <subcommand>\n\n\
                 Subcommands:\n\
                   info       Emit engine metadata JSON (default)\n\
                   providers  List configured AI providers JSON\n\
                   demo-tx    Run an atomic timeline transaction + Undo/Redo smoke test\n\
                   --version  Print CLI version\n\
                   --help     Print this help message"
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
        other => {
            eprintln!(
                "unknown subcommand '{other}'. expected: info | providers | demo-tx | --help | --version"
            );
            ExitCode::FAILURE
        }
    }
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
