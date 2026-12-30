// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Standards-compliant ISO BMFF (`.mp4`) container prober built on `shiguredo_mp4`.
//!
//! Extracts top-level boxes (`ftyp`, `moov`, `mdat`), per-track codec metadata,
//! duration in milliseconds, sample/frame counts, and file size without GPL dependencies.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use shiguredo_mp4::TrackKind;
use shiguredo_mp4::boxes::SampleEntry;
use shiguredo_mp4::demux::{Input, Mp4FileDemuxer};

use crate::error::{ContainerError, ContainerResult};

/// Summary of a top-level ISO BMFF box discovered in an `.mp4` stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mp4BoxSummary {
    /// Four-character ISO BMFF box type (e.g. `"ftyp"`, `"moov"`, `"mdat"`).
    pub box_type: String,
    /// Total box size in bytes including header.
    pub size_bytes: u64,
}

/// Detailed probe metadata for a single track inside an `.mp4` container.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mp4TrackProbe {
    /// ISO BMFF track identifier (`tkhd.track_id`).
    pub track_id: u32,
    /// Track kind (`"video"`, `"audio"`, or `"subtitle"`).
    pub kind: String,
    /// Four-character codec identifier (e.g. `"av01"`, `"Opus"`, `"avc1"`).
    pub codec: String,
    /// Media timescale in ticks per second.
    pub timescale: u32,
    /// Media duration in `timescale` ticks.
    pub duration: u64,
    /// Media duration converted to milliseconds.
    pub duration_ms: u64,
    /// Number of samples (frames or audio packets) in this track.
    pub sample_count: usize,
    /// Number of sync/keyframe samples in this track.
    pub keyframe_count: usize,
    /// Video width in pixels, if visual track.
    pub width: Option<u16>,
    /// Video height in pixels, if visual track.
    pub height: Option<u16>,
    /// Audio sample rate in Hz, if audio track.
    pub audio_sample_rate: Option<u32>,
    /// Audio channel count, if audio track.
    pub audio_channels: Option<u16>,
}

/// Structured probe report for an `.mp4` file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mp4ProbeSummary {
    /// Total `.mp4` file size on disk in bytes.
    pub file_size_bytes: u64,
    /// Overall container duration in milliseconds (maximum across tracks).
    pub duration_ms: u64,
    /// Total video frame count (falls back to total sample count when audio-only).
    pub frame_count: usize,
    /// Primary codec identifier (video track codec if present, otherwise first track codec).
    pub codec: String,
    /// Audio track codec identifier if an audio track is present.
    pub audio_codec: Option<String>,
    /// Whether a non-zero `ftyp` box was found at the top level.
    pub has_ftyp: bool,
    /// Whether a non-zero `moov` box was found at the top level.
    pub has_moov: bool,
    /// Whether a non-zero `mdat` box was found at the top level.
    pub has_mdat: bool,
    /// Ordered list of top-level ISO BMFF boxes.
    pub boxes: Vec<Mp4BoxSummary>,
    /// Per-track metadata summaries.
    pub tracks: Vec<Mp4TrackProbe>,
}

/// Scans top-level ISO BMFF boxes from raw `.mp4` bytes.
#[must_use]
pub fn scan_top_level_boxes(data: &[u8]) -> Vec<Mp4BoxSummary> {
    let mut boxes = Vec::new();
    let mut offset: usize = 0;

    while offset + 8 <= data.len() {
        let size32 = u32::from_be_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]);
        let fourcc = &data[offset + 4..offset + 8];
        let size: u64 = if size32 == 1 {
            if offset + 16 > data.len() {
                break;
            }
            u64::from_be_bytes([
                data[offset + 8],
                data[offset + 9],
                data[offset + 10],
                data[offset + 11],
                data[offset + 12],
                data[offset + 13],
                data[offset + 14],
                data[offset + 15],
            ])
        } else if size32 == 0 {
            (data.len() - offset) as u64
        } else {
            u64::from(size32)
        };

        let Ok(size_usize) = usize::try_from(size) else {
            break;
        };
        let min_size = if size32 == 1 { 16 } else { 8 };
        if size_usize < min_size || offset.saturating_add(size_usize) > data.len() {
            break;
        }

        boxes.push(Mp4BoxSummary {
            box_type: String::from_utf8_lossy(fourcc).into_owned(),
            size_bytes: size,
        });
        offset += size_usize;
    }

    boxes
}

/// Probes raw `.mp4` bytes into a structured [`Mp4ProbeSummary`].
pub fn probe_mp4_bytes(data: &[u8]) -> ContainerResult<Mp4ProbeSummary> {
    if data.len() < 16 {
        return Err(ContainerError::Mp4Codec(
            "MP4 input too short to contain valid boxes".to_string(),
        ));
    }

    let boxes = scan_top_level_boxes(data);
    let has_ftyp = boxes
        .iter()
        .any(|b| b.box_type == "ftyp" && b.size_bytes > 0);
    let has_moov = boxes
        .iter()
        .any(|b| b.box_type == "moov" && b.size_bytes > 0);
    let has_mdat = boxes
        .iter()
        .any(|b| b.box_type == "mdat" && b.size_bytes > 0);

    let mut demuxer = Mp4FileDemuxer::new();
    demuxer.handle_input(Input { position: 0, data });

    let raw_tracks = demuxer
        .tracks()
        .map_err(|e| ContainerError::Mp4Codec(e.to_string()))?;
    if raw_tracks.is_empty() {
        return Err(ContainerError::Mp4Codec(
            "MP4 container contains zero media tracks".to_string(),
        ));
    }

    let mut track_map: HashMap<u32, Mp4TrackProbe> = HashMap::with_capacity(raw_tracks.len());
    let mut track_order: Vec<u32> = Vec::with_capacity(raw_tracks.len());

    for t in raw_tracks {
        let timescale = t.timescale.get();
        let duration_ms = ticks_to_ms(t.duration, timescale);
        track_order.push(t.track_id);
        track_map.insert(
            t.track_id,
            Mp4TrackProbe {
                track_id: t.track_id,
                kind: track_kind_str(t.kind).to_string(),
                codec: "unknown".to_string(),
                timescale,
                duration: t.duration,
                duration_ms,
                sample_count: 0,
                keyframe_count: 0,
                width: None,
                height: None,
                audio_sample_rate: None,
                audio_channels: None,
            },
        );
    }

    const MAX_PROBE_SAMPLES: u64 = 500_000;
    let mut total_samples: u64 = 0;
    while let Some(sample) = demuxer
        .next_sample()
        .map_err(|e| ContainerError::Mp4Codec(e.to_string()))?
    {
        total_samples += 1;
        if total_samples > MAX_PROBE_SAMPLES {
            return Err(ContainerError::InvalidArgument(format!(
                "MP4 sample count exceeds maximum probe limit ({MAX_PROBE_SAMPLES})"
            )));
        }
        if let Some(entry) = track_map.get_mut(&sample.track.track_id) {
            entry.sample_count += 1;
            if sample.keyframe {
                entry.keyframe_count += 1;
            }
            if let Some(sample_entry) = sample.sample_entry {
                apply_sample_entry_metadata(entry, sample_entry);
            }
        }
    }

    let tracks: Vec<Mp4TrackProbe> = track_order
        .into_iter()
        .filter_map(|id| track_map.remove(&id))
        .collect();

    let duration_ms = tracks.iter().map(|t| t.duration_ms).max().unwrap_or(0);
    let video_track = tracks.iter().find(|t| t.kind == "video");
    let audio_track = tracks.iter().find(|t| t.kind == "audio");

    let frame_count = video_track.map_or_else(
        || tracks.iter().map(|t| t.sample_count).sum(),
        |t| t.sample_count,
    );
    let codec = video_track
        .or_else(|| tracks.first())
        .map_or_else(|| "unknown".to_string(), |t| t.codec.clone());
    let audio_codec = audio_track.map(|t| t.codec.clone());

    Ok(Mp4ProbeSummary {
        file_size_bytes: data.len() as u64,
        duration_ms,
        frame_count,
        codec,
        audio_codec,
        has_ftyp,
        has_moov,
        has_mdat,
        boxes,
        tracks,
    })
}

/// Maximum MP4 file size accepted by in-memory `probe_mp4_file` (256 MiB).
const MAX_IN_MEMORY_PROBE_BYTES: u64 = 256 * 1024 * 1024;

/// Opens an `.mp4` file from disk and probes its tracks, codecs, and ISO BMFF boxes.
pub fn probe_mp4_file(path: &Path) -> ContainerResult<Mp4ProbeSummary> {
    let meta = fs::metadata(path).map_err(|e| ContainerError::io(path, e))?;
    if meta.len() > MAX_IN_MEMORY_PROBE_BYTES {
        return Err(ContainerError::InvalidArgument(format!(
            "MP4 file size {} exceeds in-memory probe ceiling {MAX_IN_MEMORY_PROBE_BYTES}; use streaming_mp4_reader",
            meta.len()
        )));
    }
    let data = fs::read(path).map_err(|e| ContainerError::io(path, e))?;
    probe_mp4_bytes(&data)
}

fn ticks_to_ms(duration_ticks: u64, timescale: u32) -> u64 {
    if timescale == 0 {
        return 0;
    }
    let scaled = u128::from(duration_ticks) * 1_000 / u128::from(timescale);
    u64::try_from(scaled).unwrap_or(u64::MAX)
}

fn track_kind_str(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Video => "video",
        TrackKind::Audio => "audio",
        TrackKind::Subtitle => "subtitle",
    }
}

fn apply_sample_entry_metadata(track: &mut Mp4TrackProbe, entry: &SampleEntry) {
    match entry {
        SampleEntry::Av01(b) => {
            track.codec = "av01".to_string();
            track.width = Some(b.visual.width);
            track.height = Some(b.visual.height);
        }
        SampleEntry::Avc1(b) => {
            track.codec = "avc1".to_string();
            track.width = Some(b.visual.width);
            track.height = Some(b.visual.height);
        }
        SampleEntry::Hev1(b) => {
            track.codec = "hev1".to_string();
            track.width = Some(b.visual.width);
            track.height = Some(b.visual.height);
        }
        SampleEntry::Hvc1(b) => {
            track.codec = "hvc1".to_string();
            track.width = Some(b.visual.width);
            track.height = Some(b.visual.height);
        }
        SampleEntry::Vp08(b) => {
            track.codec = "vp08".to_string();
            track.width = Some(b.visual.width);
            track.height = Some(b.visual.height);
        }
        SampleEntry::Vp09(b) => {
            track.codec = "vp09".to_string();
            track.width = Some(b.visual.width);
            track.height = Some(b.visual.height);
        }
        SampleEntry::Opus(b) => {
            track.codec = "Opus".to_string();
            track.audio_sample_rate = Some(b.dops_box.input_sample_rate);
            track.audio_channels = Some(b.audio.channelcount);
        }
        SampleEntry::Mp4a(b) => {
            track.codec = "mp4a".to_string();
            track.audio_sample_rate = Some(u32::from(b.audio.samplerate.integer));
            track.audio_channels = Some(b.audio.channelcount);
        }
        SampleEntry::Flac(b) => {
            track.codec = "fLaC".to_string();
            track.audio_sample_rate = Some(u32::from(b.audio.samplerate.integer));
            track.audio_channels = Some(b.audio.channelcount);
        }
        SampleEntry::Stpp(_) => track.codec = "stpp".to_string(),
        SampleEntry::Wvtt(_) => track.codec = "wvtt".to_string(),
        SampleEntry::Tx3g(_) => track.codec = "tx3g".to_string(),
        SampleEntry::Encv(_) => track.codec = "encv".to_string(),
        SampleEntry::Enca(_) => track.codec = "enca".to_string(),
        SampleEntry::Unknown(_) => track.codec = "unknown".to_string(),
    }
}
