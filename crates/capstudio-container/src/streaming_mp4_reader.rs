// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Zero-full-file-RAM streaming ISO BMFF (`.mp4`) reader (`shiguredo_mp4`).

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

use shiguredo_mp4::TrackKind;
use shiguredo_mp4::boxes::SampleEntry;
use shiguredo_mp4::demux::Mp4FileDemuxer;

use crate::error::{ContainerError, ContainerResult};
use crate::streaming_mp4::{StreamingDemuxedSample, StreamingTrackSummary};

const MAX_METADATA_READ_BYTES: usize = 32 * 1024 * 1024;
const MAX_TOTAL_METADATA_BYTES: usize = 128 * 1024 * 1024;
const MAX_SAMPLE_PAYLOAD_BYTES: usize = 64 * 1024 * 1024;
const MAX_DEMUX_INPUT_STEPS: usize = 4096;

/// Streaming ISO BMFF `.mp4` reader that parses `ftyp`/`moov` incrementally and reads individual
/// sample payloads on demand via `seek` + `read_exact` (zero full-file RAM load).
pub struct StreamingMp4Reader<R: Read + Seek> {
    reader: R,
    file_len: u64,
    demuxer: Mp4FileDemuxer,
    tracks: Vec<StreamingTrackSummary>,
}

impl StreamingMp4Reader<File> {
    /// Opens an `.mp4` file from disk for streaming sample reads without `fs::read`.
    pub fn open_file(path: &Path) -> ContainerResult<Self> {
        Self::new(File::open(path).map_err(|e| ContainerError::io(path, e))?)
    }
}

impl<R: Read + Seek> StreamingMp4Reader<R> {
    /// Initializes a streaming MP4 reader over any `Read + Seek` source.
    pub fn new(mut reader: R) -> ContainerResult<Self> {
        let file_len = reader.seek(SeekFrom::End(0)).map_err(stream_io)?;
        if file_len < 16 {
            return Err(ContainerError::Mp4Codec(
                "MP4 stream too short to contain valid boxes".into(),
            ));
        }
        let mut demuxer = Mp4FileDemuxer::new();
        let mut total_metadata_bytes: usize = 0;
        let mut scratch = Vec::new();
        for _ in 0..MAX_DEMUX_INPUT_STEPS {
            let Some(req) = demuxer.required_input() else {
                break;
            };
            if req.position >= file_len {
                return Err(ContainerError::Mp4Codec(format!(
                    "MP4 offset {} beyond stream length {file_len}",
                    req.position
                )));
            }
            let remaining = file_len - req.position;
            let read_len = match req.size {
                Some(n) if (n as u64) <= remaining => n,
                Some(n) => {
                    return Err(ContainerError::Mp4Codec(format!(
                        "truncated MP4 box: needed {n}, left {remaining}"
                    )));
                }
                None => usize::try_from(remaining)
                    .map_err(|_| ContainerError::Mp4Codec("MP4 box exceeds memory limit".into()))?,
            };
            if read_len > MAX_METADATA_READ_BYTES {
                return Err(ContainerError::Mp4Codec(format!(
                    "MP4 metadata read ({read_len} B) exceeds 32 MiB cap"
                )));
            }
            total_metadata_bytes = total_metadata_bytes.saturating_add(read_len);
            if total_metadata_bytes > MAX_TOTAL_METADATA_BYTES {
                return Err(ContainerError::Mp4Codec(format!(
                    "cumulative MP4 metadata I/O ({total_metadata_bytes} B) exceeds 128 MiB cap"
                )));
            }
            reader.seek(SeekFrom::Start(req.position)).map_err(stream_io)?;
            scratch.resize(read_len, 0);
            reader.read_exact(&mut scratch).map_err(stream_io)?;
            demuxer.handle_input(req.to_input(&scratch));
        }
        if demuxer.required_input().is_some() {
            return Err(ContainerError::Mp4Codec(
                "MP4 metadata scan exceeded step limit".into(),
            ));
        }
        let tracks = extract_track_summaries(&mut demuxer)?;
        Ok(Self {
            reader,
            file_len,
            demuxer,
            tracks,
        })
    }

    /// Returns parsed track and codec summaries discovered in `moov`.
    #[must_use]
    pub fn tracks(&self) -> &[StreamingTrackSummary] {
        &self.tracks
    }

    /// Returns total byte length of the underlying MP4 stream.
    #[must_use]
    pub fn file_size_bytes(&self) -> u64 {
        self.file_len
    }

    /// Seeks all tracks to `position`.
    pub fn seek(&mut self, position: Duration) -> ContainerResult<()> {
        self.demuxer.seek(position).map_err(codec_err)
    }

    /// Seeks all tracks to `position_ms` milliseconds from the start of the timeline.
    pub fn seek_to_ms(&mut self, position_ms: u64) -> ContainerResult<()> {
        self.seek(Duration::from_millis(position_ms))
    }

    /// Streams the next sample payload on demand via `seek` + `read_exact`, or returns `None` at EOF.
    pub fn next_sample(&mut self) -> ContainerResult<Option<StreamingDemuxedSample>> {
        let Some(sample) = self.demuxer.next_sample().map_err(codec_err)? else {
            return Ok(None);
        };
        if sample.data_size > MAX_SAMPLE_PAYLOAD_BYTES {
            return Err(ContainerError::Mp4Codec(format!(
                "sample size {} exceeds 64 MiB cap",
                sample.data_size
            )));
        }
        let end = sample
            .data_offset
            .checked_add(sample.data_size as u64)
            .ok_or_else(|| ContainerError::Mp4Codec("sample offset overflow".into()))?;
        if end > self.file_len {
            return Err(ContainerError::Mp4Codec(format!(
                "sample range {}..{end} exceeds stream length {}",
                sample.data_offset, self.file_len
            )));
        }
        self.reader
            .seek(SeekFrom::Start(sample.data_offset))
            .map_err(stream_io)?;
        let mut payload = vec![0_u8; sample.data_size];
        self.reader.read_exact(&mut payload).map_err(stream_io)?;
        Ok(Some(StreamingDemuxedSample {
            track_id: sample.track.track_id,
            kind: track_kind_str(sample.track.kind).to_string(),
            keyframe: sample.keyframe,
            timestamp: sample.timestamp,
            duration: sample.duration,
            composition_time_offset: sample.composition_time_offset,
            data_offset: sample.data_offset,
            payload,
        }))
    }
}

fn extract_track_summaries(
    demuxer: &mut Mp4FileDemuxer,
) -> ContainerResult<Vec<StreamingTrackSummary>> {
    let raw_tracks = demuxer.tracks().map_err(codec_err)?;
    if raw_tracks.is_empty() {
        return Err(ContainerError::Mp4Codec(
            "MP4 container contains zero media tracks".into(),
        ));
    }
    let mut map: HashMap<u32, StreamingTrackSummary> = HashMap::with_capacity(raw_tracks.len());
    let mut order: Vec<u32> = Vec::with_capacity(raw_tracks.len());
    for t in raw_tracks {
        let ts = t.timescale.get();
        let duration_ms =
            u64::try_from(u128::from(t.duration) * 1_000 / u128::from(ts)).unwrap_or(u64::MAX);
        order.push(t.track_id);
        map.insert(
            t.track_id,
            StreamingTrackSummary {
                track_id: t.track_id,
                kind: track_kind_str(t.kind).to_string(),
                codec: "unknown".into(),
                timescale: ts,
                duration: t.duration,
                duration_ms,
                width: None,
                height: None,
                audio_sample_rate: None,
                audio_channels: None,
                codec_config: Vec::new(),
            },
        );
    }
    const MAX_TRACK_SUMMARY_PROBE_SAMPLES: usize = 4_096;
    let mut remaining = map.len();
    let mut probed = 0usize;
    while remaining > 0 && probed < MAX_TRACK_SUMMARY_PROBE_SAMPLES {
        let Some(sample) = demuxer.next_sample().map_err(codec_err)? else {
            break;
        };
        probed += 1;
        if let Some(entry) = sample.sample_entry
            && let Some(s) = map.get_mut(&sample.track.track_id)
            && s.codec == "unknown"
        {
            apply_sample_entry(s, entry);
            remaining -= 1;
        }
    }
    demuxer.seek(Duration::ZERO).map_err(codec_err)?;
    Ok(order.into_iter().filter_map(|id| map.remove(&id)).collect())
}

fn apply_sample_entry(s: &mut StreamingTrackSummary, entry: &SampleEntry) {
    match entry {
        SampleEntry::Av01(b) => {
            (s.codec, s.width, s.height, s.codec_config) = (
                "av01".into(),
                Some(b.visual.width),
                Some(b.visual.height),
                b.av1c_box.config_obus.clone(),
            );
        }
        SampleEntry::Avc1(b) => {
            (s.codec, s.width, s.height, s.codec_config) = (
                "avc1".into(),
                Some(b.visual.width),
                Some(b.visual.height),
                b.avcc_box.sps_list.first().cloned().unwrap_or_default(),
            );
        }
        SampleEntry::Opus(b) => {
            (s.codec, s.audio_sample_rate, s.audio_channels) = (
                "Opus".into(),
                Some(b.dops_box.input_sample_rate),
                Some(b.audio.channelcount),
            );
        }
        SampleEntry::Mp4a(b) => {
            (s.codec, s.audio_sample_rate, s.audio_channels) = (
                "mp4a".into(),
                Some(u32::from(b.audio.samplerate.integer)),
                Some(b.audio.channelcount),
            );
            s.codec_config = b
                .esds_box
                .es
                .dec_config_descr
                .dec_specific_info
                .as_ref()
                .map(|d| d.payload.clone())
                .unwrap_or_default();
        }
        SampleEntry::Hev1(b) => {
            (s.codec, s.width, s.height) =
                ("hev1".into(), Some(b.visual.width), Some(b.visual.height));
        }
        SampleEntry::Hvc1(b) => {
            (s.codec, s.width, s.height) =
                ("hvc1".into(), Some(b.visual.width), Some(b.visual.height));
        }
        SampleEntry::Vp08(b) => {
            (s.codec, s.width, s.height) =
                ("vp08".into(), Some(b.visual.width), Some(b.visual.height));
        }
        SampleEntry::Vp09(b) => {
            (s.codec, s.width, s.height) =
                ("vp09".into(), Some(b.visual.width), Some(b.visual.height));
        }
        SampleEntry::Flac(b) => {
            (s.codec, s.audio_sample_rate, s.audio_channels) = (
                "fLaC".into(),
                Some(u32::from(b.audio.samplerate.integer)),
                Some(b.audio.channelcount),
            );
        }
        _ => s.codec = "other".into(),
    }
}

fn track_kind_str(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Video => "video",
        TrackKind::Audio => "audio",
        TrackKind::Subtitle => "subtitle",
    }
}

fn codec_err(err: impl std::fmt::Display) -> ContainerError {
    ContainerError::Mp4Codec(err.to_string())
}

fn stream_io(err: std::io::Error) -> ContainerError {
    ContainerError::io("<stream>", err)
}
