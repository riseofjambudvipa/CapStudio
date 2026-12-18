// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Deterministic CLI Performance Benchmark Subcommand
// Module:      crates/capstudio-cli/src/bench_cmd.rs
// Purpose:     Implements `capstudio-cli bench [--iterations <N>]` exercising
//              real workloads across timeline, interchange, MP4 container, and
//              C2PA 2.5 Ed25519 signing/verification crates.
// =============================================================================

use std::env;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::process::{self, ExitCode};
use std::time::Instant;

use capstudio_api::{Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_c2pa::{
    BmffHashAlgorithm, C2paAction, C2paSpecVersion, ContentCredentialsSigner,
    ContentCredentialsVerifier, DigitalSourceType, Ed25519C2paSigner, Ed25519C2paVerifier,
    SignedC2paManifest, SigningRequest, embed_c2pa_uuid_box, extract_c2pa_uuid_box,
};
use capstudio_container::{
    EncodedAudioPacket, EncodedVideoPacket, Mp4ExportConfig, Mp4MediaMuxer, probe_mp4_file,
};
use capstudio_interchange::fcpxml::FCPXML_VERSION;
use capstudio_interchange::{
    AssetClip, AssetResource, Composable, ExternalReference, FcpxmlDocument, FcpxmlTime,
    FormatResource, MediaReference, RationalTime as OtioRationalTime, Resources, Sequence,
    SpineItem, TcFormat, TimeRange, Timebase, Timecode, Timeline as OtioTimeline,
    Track as OtioTrack, TrackKind as OtioTrackKind,
};
use capstudio_timeline::TimelineEngine;
use serde_json::{Value, json};

const BENCH_SCHEMA_VERSION: u32 = 1;
const DEFAULT_ITERATIONS: u32 = 3;
const MIN_ITERATIONS: u32 = 1;
const MAX_ITERATIONS: u32 = 50;
const TIMELINE_CLIP_COUNT: usize = 200;

const SAMPLE_WIDTH: u16 = 320;
const SAMPLE_HEIGHT: u16 = 180;
const SAMPLE_VIDEO_FRAMES: usize = 30;
const SAMPLE_AUDIO_PACKETS: usize = 50;

const BENCH_C2PA_SEED: [u8; 32] = [
    0x43, 0x61, 0x70, 0x53, 0x74, 0x75, 0x64, 0x69, 0x6F, 0x2D, 0x42, 0x65, 0x6E, 0x63, 0x68, 0x2D,
    0x43, 0x32, 0x50, 0x41, 0x2D, 0x32, 0x35, 0x2D, 0x53, 0x65, 0x65, 0x64, 0x2D, 0x30, 0x30, 0x31,
];

struct BenchMetric {
    name: &'static str,
    iterations: u32,
    total_ms: f64,
    mean_ms: f64,
    min_ms: f64,
    max_ms: f64,
    throughput_ops_per_sec: f64,
    budget_ms: f64,
    passed: bool,
}

impl BenchMetric {
    fn to_json(&self) -> Value {
        json!({
            "name": self.name, "iterations": self.iterations,
            "total_ms": self.total_ms, "mean_ms": self.mean_ms,
            "min_ms": self.min_ms, "max_ms": self.max_ms,
            "throughput_ops_per_sec": self.throughput_ops_per_sec,
            "budget_ms": self.budget_ms, "passed": self.passed,
        })
    }
}

pub fn run_bench(args: &[String]) -> ExitCode {
    let iterations = match parse_iterations(args) {
        Ok(n) => n,
        Err(msg) => {
            eprintln!("bench argument error: {msg}");
            return ExitCode::FAILURE;
        }
    };

    match execute_cli_benchmarks(iterations) {
        Ok(report) => match serde_json::to_string_pretty(&report) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("bench serialization error: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("bench failed: {e}");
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
        } else {
            return Err(format!(
                "unknown bench flag '{arg}'. expected: --iterations <1..=50>"
            ));
        };
        let parsed = raw_val
            .parse::<u32>()
            .map_err(|_| format!("invalid --iterations value '{raw_val}'"))?;
        if !(MIN_ITERATIONS..=MAX_ITERATIONS).contains(&parsed) {
            return Err(format!(
                "--iterations must be in {MIN_ITERATIONS}..={MAX_ITERATIONS}, got {parsed}"
            ));
        }
        iterations = parsed;
        idx += 1;
    }
    Ok(iterations)
}

fn time_workload<F>(
    name: &'static str,
    iterations: u32,
    budget_ms: f64,
    mut workload: F,
) -> Result<BenchMetric, String>
where
    F: FnMut(u32) -> Result<(), String>,
{
    let mut total_ms = 0.0_f64;
    let mut min_ms = f64::INFINITY;
    let mut max_ms = 0.0_f64;

    for iter in 0..iterations {
        let start = Instant::now();
        workload(iter)?;
        let elapsed_ms = start.elapsed().as_secs_f64() * 1_000.0;
        total_ms += elapsed_ms;
        min_ms = min_ms.min(elapsed_ms);
        max_ms = max_ms.max(elapsed_ms);
    }

    let iters_f64 = f64::from(iterations);
    let mean_ms = total_ms / iters_f64;
    let throughput_ops_per_sec = if total_ms > 0.0 {
        iters_f64 / (total_ms / 1_000.0)
    } else {
        0.0
    };

    Ok(BenchMetric {
        name,
        iterations,
        total_ms,
        mean_ms,
        min_ms,
        max_ms,
        throughput_ops_per_sec,
        budget_ms,
        passed: mean_ms <= budget_ms,
    })
}

fn execute_cli_benchmarks(iterations: u32) -> Result<Value, String> {
    let suite_start = Instant::now();

    let m_timeline = time_workload("timeline_200_clip_tx_undo_redo", iterations, 1_000.0, |_| {
        bench_timeline_200_clips()
    })?;
    let m_interchange = time_workload(
        "interchange_otio_fcpxml_roundtrip",
        iterations,
        1_000.0,
        |_| bench_interchange_roundtrip(),
    )?;
    let m_container = time_workload(
        "container_mp4_mux_probe_1s",
        iterations,
        1_000.0,
        bench_container_mux_probe,
    )?;

    // Pre-build a deterministic 1s MP4 buffer once so the C2PA benchmark isolates sign+verify.
    let seed_mp4_path = env::temp_dir().join(format!("capstudio_bench_c2pa_seed_{}.mp4", process::id()));
    mux_sample_mp4(&seed_mp4_path)?;
    let seed_mp4_bytes = fs::read(&seed_mp4_path)
        .map_err(|e| format!("failed to read seed MP4 {}: {e}", seed_mp4_path.display()))?;
    let _ = fs::remove_file(&seed_mp4_path);

    let m_c2pa = time_workload("c2pa_ed25519_sign_verify", iterations, 1_000.0, |_| {
        bench_c2pa_sign_verify(&seed_mp4_bytes)
    })?;

    let metrics = [m_timeline, m_interchange, m_container, m_c2pa];
    let all_passed = metrics.iter().all(|m| m.passed);
    let total_duration_ms = suite_start.elapsed().as_secs_f64() * 1_000.0;

    Ok(json!({
        "schema_version": BENCH_SCHEMA_VERSION,
        "iterations": iterations,
        "total_duration_ms": total_duration_ms,
        "all_passed": all_passed,
        "metrics": metrics.iter().map(BenchMetric::to_json).collect::<Vec<_>>(),
    }))
}

fn bench_timeline_200_clips() -> Result<(), String> {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(), name: "Video 1".into(), kind: TrackKind::Video,
        }))
        .map_err(|e| e.to_string())?;
    engine
        .execute(TimelineCommand::BeginGroup { label: "Bench 200-clip batch".into() })
        .map_err(|e| e.to_string())?;

    let clip_dur = RationalTime::from_frames(30, 30_000, 1_001).map_err(|e| e.to_string())?;
    for idx in 0..TIMELINE_CLIP_COUNT {
        let start =
            RationalTime::from_frames((idx as i64) * 30, 30_000, 1_001).map_err(|e| e.to_string())?;
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: format!("bench-clip-{idx}"), track_id: "v1".into(),
                asset_ref: format!("media://bench_{idx}.mp4"),
                start, duration: clip_dur, source_in: RationalTime::ZERO,
            }))
            .map_err(|e| e.to_string())?;
    }

    engine.execute(TimelineCommand::CommitGroup).map_err(|e| e.to_string())?;
    engine.execute(TimelineCommand::Undo).map_err(|e| e.to_string())?;
    if !engine.snapshot().clips.is_empty() {
        return Err("expected 0 clips after undo".to_owned());
    }
    engine.execute(TimelineCommand::Redo).map_err(|e| e.to_string())?;
    let count = engine.snapshot().clips.len();
    if count != TIMELINE_CLIP_COUNT {
        return Err(format!("expected {TIMELINE_CLIP_COUNT} clips after redo, got {count}"));
    }
    black_box(count);
    Ok(())
}

fn bench_interchange_roundtrip() -> Result<(), String> {
    let tb = Timebase::FPS_29_97;
    let start_tc = Timecode::new(1, 0, 0, 0, tb, true).map_err(|e| e.to_string())?;

    // OTIO serialize + deserialize roundtrip
    let mut otio = OtioTimeline::new(
        "Bench Conform",
        Some(OtioRationalTime::from_frames(start_tc.to_frames() as i64, tb)),
    );
    let mut v1 = OtioTrack::new("V1", OtioTrackKind::Video);
    for idx in 0..8_i64 {
        let range = TimeRange::new(
            OtioRationalTime::from_frames(idx * 60, tb),
            OtioRationalTime::from_frames(60, tb),
        );
        let media = MediaReference::External(ExternalReference::new(
            format!("clip_{idx}.mp4"), format!("file:///media/clip_{idx}.mp4"), Some(range.clone()),
        ));
        v1.children.push(Composable::Clip(capstudio_interchange::Clip::new(
            format!("Scene_{idx}"), media, Some(range),
        )));
    }
    otio.tracks.children.push(Composable::Track(v1));
    let otio_json = otio.to_json_pretty().map_err(|e| e.to_string())?;
    let otio_parsed = OtioTimeline::from_json(&otio_json).map_err(|e| e.to_string())?;
    if otio_parsed.tracks.children.len() != 1 {
        return Err("OTIO roundtrip track count mismatch".to_owned());
    }

    // FCPXML 1.11 serialize + deserialize roundtrip
    let ft = |frames: i64| FcpxmlTime::from_frames(frames, tb);
    let doc = FcpxmlDocument {
        version: FCPXML_VERSION.to_owned(),
        resources: Resources {
            formats: vec![FormatResource {
                id: "r1".to_owned(), name: "FFVideoFormat1080p2997".to_owned(),
                frame_duration: ft(1), width: 1920, height: 1080,
            }],
            assets: vec![AssetResource {
                id: "r2".to_owned(), name: "Bench_Clip".to_owned(),
                start: FcpxmlTime::zero(), duration: ft(300), has_video: true,
                has_audio: false, format_ref: Some("r1".to_owned()),
                src: "file:///media/bench.mp4".to_owned(),
            }],
            media: Vec::new(),
        },
        event_name: "Bench Event".to_owned(),
        project_name: "Bench Project".to_owned(),
        sequence: Sequence {
            format_ref: "r1".to_owned(), duration: ft(300),
            tc_start: ft(start_tc.to_frames() as i64), tc_format: TcFormat::Df,
            audio_layout: Some("stereo".to_owned()), audio_rate: Some("48k".to_owned()),
            spine: vec![SpineItem::AssetClip(AssetClip {
                asset_ref: "r2".to_owned(), name: "Bench_Clip".to_owned(),
                offset: FcpxmlTime::zero(), start: FcpxmlTime::zero(), duration: ft(300),
                lane: None, tc_format: Some(TcFormat::Df), lane_items: Vec::new(),
                markers: Vec::new(), chapter_markers: Vec::new(),
            })],
        },
    };
    let xml = doc.to_xml().map_err(|e| e.to_string())?;
    let parsed_doc = FcpxmlDocument::from_xml(&xml).map_err(|e| e.to_string())?;
    if parsed_doc.version != FCPXML_VERSION || parsed_doc.sequence.spine.len() != 1 {
        return Err("FCPXML 1.11 roundtrip mismatch".to_owned());
    }
    black_box((otio_json.len(), xml.len()));
    Ok(())
}

fn mux_sample_mp4(path: &Path) -> Result<u64, String> {
    let config = Mp4ExportConfig {
        width: SAMPLE_WIDTH, height: SAMPLE_HEIGHT, video_timescale: 90_000,
        audio_sample_rate: 48_000, audio_channels: 2,
        expected_video_samples: SAMPLE_VIDEO_FRAMES,
        expected_audio_samples: SAMPLE_AUDIO_PACKETS,
    };
    let mut muxer = Mp4MediaMuxer::new(config).map_err(|e| e.to_string())?;
    for idx in 0..SAMPLE_VIDEO_FRAMES {
        let mut payload = vec![0x12u8, 0x00, 0x0A, 0x0A, 0x00, 0x00, 0x00, 0x02];
        payload.extend_from_slice(&(idx as u32).to_be_bytes());
        muxer
            .push_video_packet(&EncodedVideoPacket {
                duration_ticks: 3_000, keyframe: idx % 15 == 0, payload,
            })
            .map_err(|e| e.to_string())?;
    }
    for idx in 0..SAMPLE_AUDIO_PACKETS {
        let mut payload = vec![0xF8u8, 0xFF, 0xFE, 0x00];
        payload.extend_from_slice(&(idx as u16).to_be_bytes());
        muxer
            .push_audio_packet(&EncodedAudioPacket { duration_ticks: 960, payload })
            .map_err(|e| e.to_string())?;
    }
    muxer.finalize_to_file(path).map_err(|e| e.to_string())
}

fn bench_container_mux_probe(iter: u32) -> Result<(), String> {
    let tmp_path = env::temp_dir().join(format!("capstudio_bench_mux_{}_{}.mp4", process::id(), iter));
    let mux_res = (|| {
        let bytes = mux_sample_mp4(&tmp_path)?;
        let summary = probe_mp4_file(&tmp_path).map_err(|e| e.to_string())?;
        black_box((bytes, summary));
        Ok(())
    })();
    let _ = fs::remove_file(&tmp_path);
    mux_res
}

fn bench_c2pa_sign_verify(mp4_bytes: &[u8]) -> Result<(), String> {
    let signer = Ed25519C2paSigner::from_seed(BENCH_C2PA_SEED);
    let request = SigningRequest {
        spec_version: C2paSpecVersion::V2_5,
        claim_generator: "CapStudio Bench".to_owned(),
        instance_id: format!("urn:capstudio:bench:c2pa:{}", mp4_bytes.len()),
        created_at_utc: "2026-12-18T00:00:00Z".to_owned(),
        actions: vec![C2paAction {
            action: "c2pa.created".to_owned(),
            software_agent: "CapStudio Bench".to_owned(),
            digital_source_type: DigitalSourceType::AlgorithmicMedia,
        }],
        hash_alg: BmffHashAlgorithm::Sha256,
        ai_training_opt_out: true,
    };
    let manifest = signer.sign_bmff(mp4_bytes, &request).map_err(|e| e.to_string())?;
    let manifest_bytes = serde_json::to_vec(&manifest).map_err(|e| e.to_string())?;
    let signed_mp4 = embed_c2pa_uuid_box(mp4_bytes, &manifest_bytes).map_err(|e| e.to_string())?;
    let extracted = extract_c2pa_uuid_box(&signed_mp4)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "missing embedded C2PA box during bench".to_owned())?;
    let parsed: SignedC2paManifest =
        serde_json::from_slice(&extracted).map_err(|e| e.to_string())?;
    let report = Ed25519C2paVerifier
        .verify_bmff(&signed_mp4, &parsed)
        .map_err(|e| e.to_string())?;
    black_box(report);
    Ok(())
}
