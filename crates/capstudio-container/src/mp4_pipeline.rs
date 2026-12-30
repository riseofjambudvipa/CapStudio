// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Real Zero-GPL MP4 video+audio muxer, demuxer, and frame-accurate scrubber
//! built directly on `shiguredo_mp4` (`av01` AV1 video + `Opus` audio).

use std::fs;
use std::num::{NonZeroU16, NonZeroU32};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use shiguredo_mp4::boxes::{
    AudioSampleEntryFields, Av01Box, Av1cBox, DopsBox, OpusBox, SampleEntry,
    VisualSampleEntryFields,
};
use shiguredo_mp4::demux::{Input, Mp4FileDemuxer};
use shiguredo_mp4::mux::{Mp4FileMuxer, Mp4FileMuxerOptions, Sample, estimate_maximum_moov_box_size};
use shiguredo_mp4::{FixedPointNumber, TrackKind, Uint};

use crate::error::{ContainerError, ContainerResult};

/// Configuration for muxing a standards-compliant AV1 + Opus `.mp4` file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mp4ExportConfig {
    /// Video frame width in pixels (must be non-zero and even).
    pub width: u16,
    /// Video frame height in pixels (must be non-zero and even).
    pub height: u16,
    /// Video timescale in ticks per second (e.g. `90_000` or `60_000`).
    pub video_timescale: u32,
    /// Audio sample rate in Hz (e.g. `48_000`).
    pub audio_sample_rate: u32,
    /// Audio channel count (`1` = mono, `2` = stereo).
    pub audio_channels: u16,
    /// Estimated sample count per track for faststart `moov` reservation.
    pub expected_video_samples: usize,
    /// Estimated audio packet count for faststart `moov` reservation.
    pub expected_audio_samples: usize,
}

impl Mp4ExportConfig {
    /// Validates video/audio parameters before opening the muxer.
    pub fn validate(&self) -> ContainerResult<()> {
        if self.width == 0 || self.height == 0 || !self.width.is_multiple_of(2) || !self.height.is_multiple_of(2) {
            return Err(ContainerError::InvalidArgument(format!(
                "MP4 dimensions must be non-zero even integers, got {}x{}",
                self.width, self.height
            )));
        }
        if self.video_timescale == 0 {
            return Err(ContainerError::InvalidArgument(
                "video_timescale must be > 0".to_string(),
            ));
        }
        if self.audio_sample_rate == 0 || self.audio_channels == 0 || self.audio_channels > 8 {
            return Err(ContainerError::InvalidArgument(format!(
                "invalid audio config: {} Hz, {} ch",
                self.audio_sample_rate, self.audio_channels
            )));
        }
        Ok(())
    }
}

/// Encoded video frame packet ready for ISO BMFF muxing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedVideoPacket {
    /// Frame duration in `video_timescale` ticks.
    pub duration_ticks: u32,
    /// Whether this packet is a random-access keyframe (IDR/sync sample).
    pub keyframe: bool,
    /// Raw encoded bitstream bytes (e.g. AV1 OBU frame unit).
    pub payload: Vec<u8>,
}

/// Encoded audio packet ready for ISO BMFF muxing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedAudioPacket {
    /// Packet duration in `audio_sample_rate` ticks (e.g. `960` for 20 ms at 48 kHz).
    pub duration_ticks: u32,
    /// Raw encoded audio packet bytes (e.g. Opus frame).
    pub payload: Vec<u8>,
}

/// Summary metadata of a track discovered during MP4 demuxing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemuxedTrackSummary {
    /// ISO BMFF track identifier (`tkhd.track_id`).
    pub track_id: u32,
    /// `"video"`, `"audio"`, or `"subtitle"`.
    pub kind: String,
    /// Media timescale in ticks per second.
    pub timescale: u32,
    /// Media duration in `timescale` ticks.
    pub duration: u64,
}

/// A single demuxed media sample extracted from an `.mp4` stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemuxedSample {
    /// Track identifier owning this sample.
    pub track_id: u32,
    /// `"video"` or `"audio"`.
    pub kind: String,
    /// Whether this sample is a random-access keyframe.
    pub keyframe: bool,
    /// Presentation timestamp in `timescale` ticks.
    pub timestamp: u64,
    /// Sample duration in `timescale` ticks.
    pub duration: u32,
    /// Raw sample payload bytes sliced from `mdat`.
    pub payload: Vec<u8>,
}

/// Builds a standards-compliant AV1 (`av01`) ISO BMFF sample entry.
fn build_av01_sample_entry(width: u16, height: u16) -> SampleEntry {
    SampleEntry::Av01(Av01Box {
        visual: VisualSampleEntryFields {
            data_reference_index: VisualSampleEntryFields::DEFAULT_DATA_REFERENCE_INDEX,
            width,
            height,
            horizresolution: VisualSampleEntryFields::DEFAULT_HORIZRESOLUTION,
            vertresolution: VisualSampleEntryFields::DEFAULT_VERTRESOLUTION,
            frame_count: VisualSampleEntryFields::DEFAULT_FRAME_COUNT,
            compressorname: VisualSampleEntryFields::NULL_COMPRESSORNAME,
            depth: VisualSampleEntryFields::DEFAULT_DEPTH,
        },
        av1c_box: Av1cBox {
            seq_profile: Uint::new(0),
            seq_level_idx_0: Uint::new(8),
            seq_tier_0: Uint::new(0),
            high_bitdepth: Uint::new(0),
            twelve_bit: Uint::new(0),
            monochrome: Uint::new(0),
            chroma_subsampling_x: Uint::new(1),
            chroma_subsampling_y: Uint::new(1),
            chroma_sample_position: Uint::new(0),
            initial_presentation_delay_minus_one: None,
            config_obus: Vec::new(),
        },
        unknown_boxes: Vec::new(),
    })
}

/// Builds a standards-compliant Opus (`Opus`) ISO BMFF sample entry.
fn build_opus_sample_entry(sample_rate: u32, channels: u16) -> SampleEntry {
    let rate_u16 = u16::try_from(sample_rate).unwrap_or(48_000);
    SampleEntry::Opus(OpusBox {
        audio: AudioSampleEntryFields {
            data_reference_index: AudioSampleEntryFields::DEFAULT_DATA_REFERENCE_INDEX,
            channelcount: channels,
            samplesize: AudioSampleEntryFields::DEFAULT_SAMPLESIZE,
            samplerate: FixedPointNumber::new(rate_u16, 0),
        },
        dops_box: DopsBox {
            output_channel_count: u8::try_from(channels).unwrap_or(2),
            pre_skip: 312,
            input_sample_rate: sample_rate,
            output_gain: 0,
        },
        unknown_boxes: Vec::new(),
    })
}

/// Real ISO BMFF `.mp4` muxer producing faststart AV1 + Opus files via `shiguredo_mp4`.
pub struct Mp4MediaMuxer {
    config: Mp4ExportConfig,
    muxer: Mp4FileMuxer,
    buffer: Vec<u8>,
    video_entry_written: bool,
    audio_entry_written: bool,
}

impl Mp4MediaMuxer {
    /// Creates a new faststart MP4 muxer for the validated export config.
    pub fn new(config: Mp4ExportConfig) -> ContainerResult<Self> {
        config.validate()?;
        let counts = [
            config.expected_video_samples.max(1),
            config.expected_audio_samples.max(1),
        ];
        let reserved = estimate_maximum_moov_box_size(&counts);
        let options = Mp4FileMuxerOptions {
            reserved_moov_box_size: reserved,
            ..Default::default()
        };
        let muxer = Mp4FileMuxer::with_options(options)
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))?;
        let buffer = muxer.initial_boxes_bytes().to_vec();
        Ok(Self {
            config,
            muxer,
            buffer,
            video_entry_written: false,
            audio_entry_written: false,
        })
    }

    /// Appends one encoded video packet into `mdat` and registers its sample table entry.
    pub fn push_video_packet(&mut self, packet: &EncodedVideoPacket) -> ContainerResult<()> {
        if packet.payload.is_empty() || packet.duration_ticks == 0 {
            return Err(ContainerError::InvalidArgument(
                "video packet must have non-empty payload and duration > 0".to_string(),
            ));
        }
        let timescale = NonZeroU32::new(self.config.video_timescale)
            .ok_or_else(|| ContainerError::InvalidArgument("zero video timescale".to_string()))?;
        let data_offset = self.buffer.len() as u64;
        self.buffer.extend_from_slice(&packet.payload);

        let sample_entry = if self.video_entry_written {
            None
        } else {
            self.video_entry_written = true;
            Some(build_av01_sample_entry(
                self.config.width,
                self.config.height,
            ))
        };

        let sample = Sample {
            track_kind: TrackKind::Video,
            sample_entry,
            keyframe: packet.keyframe,
            timescale,
            duration: packet.duration_ticks,
            composition_time_offset: None,
            data_offset,
            data_size: packet.payload.len(),
            encryption_info: None,
        };
        self.muxer
            .append_sample(&sample)
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))
    }

    /// Appends one encoded audio packet into `mdat` and registers its sample table entry.
    pub fn push_audio_packet(&mut self, packet: &EncodedAudioPacket) -> ContainerResult<()> {
        if packet.payload.is_empty() || packet.duration_ticks == 0 {
            return Err(ContainerError::InvalidArgument(
                "audio packet must have non-empty payload and duration > 0".to_string(),
            ));
        }
        let timescale = NonZeroU32::new(self.config.audio_sample_rate)
            .ok_or_else(|| ContainerError::InvalidArgument("zero audio sample rate".to_string()))?;
        let data_offset = self.buffer.len() as u64;
        self.buffer.extend_from_slice(&packet.payload);

        let sample_entry = if self.audio_entry_written {
            None
        } else {
            self.audio_entry_written = true;
            Some(build_opus_sample_entry(
                self.config.audio_sample_rate,
                self.config.audio_channels,
            ))
        };

        let sample = Sample {
            track_kind: TrackKind::Audio,
            sample_entry,
            keyframe: true,
            timescale,
            duration: packet.duration_ticks,
            composition_time_offset: None,
            data_offset,
            data_size: packet.payload.len(),
            encryption_info: None,
        };
        self.muxer
            .append_sample(&sample)
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))
    }

    /// Finalizes `moov` and `mdat` headers and returns the complete `.mp4` byte vector.
    pub fn finalize_bytes(mut self) -> ContainerResult<Vec<u8>> {
        if !self.video_entry_written && !self.audio_entry_written {
            return Err(ContainerError::InvalidArgument(
                "cannot finalize MP4 with zero media samples".to_string(),
            ));
        }
        let finalized = self
            .muxer
            .finalize()
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))?;
        for (offset, bytes) in finalized.offset_and_bytes_pairs() {
            let start = usize::try_from(offset).map_err(|_| {
                ContainerError::Mp4Codec("offset overflow during MP4 finalize".to_string())
            })?;
            let end = start.checked_add(bytes.len()).ok_or_else(|| {
                ContainerError::Mp4Codec("byte span overflow during MP4 finalize".to_string())
            })?;
            if end > self.buffer.len() {
                self.buffer.resize(end, 0);
            }
            self.buffer[start..end].copy_from_slice(bytes);
        }
        Ok(self.buffer)
    }

    /// Finalizes the `.mp4` and writes it atomically to `output_path`.
    pub fn finalize_to_file(self, output_path: &Path) -> ContainerResult<u64> {
        let bytes = self.finalize_bytes()?;
        if let Some(parent) = output_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| ContainerError::io(parent, e))?;
        }
        let tmp_path = output_path.with_extension("mp4.tmp");
        fs::write(&tmp_path, &bytes).map_err(|e| ContainerError::io(&tmp_path, e))?;
        fs::rename(&tmp_path, output_path).map_err(|e| ContainerError::io(output_path, e))?;
        Ok(bytes.len() as u64)
    }
}

/// Real ISO BMFF `.mp4` demuxer and time-based scrubber backed by `shiguredo_mp4`.
pub struct Mp4MediaDemuxer {
    data: Vec<u8>,
    demuxer: Mp4FileDemuxer,
}

impl Mp4MediaDemuxer {
    /// Opens an `.mp4` byte buffer and validates its ISO BMFF track tables.
    pub fn from_bytes(data: Vec<u8>) -> ContainerResult<Self> {
        if data.len() < 16 {
            return Err(ContainerError::Mp4Codec(
                "MP4 input too short to contain valid boxes".to_string(),
            ));
        }
        let mut demuxer = Mp4FileDemuxer::new();
        demuxer.handle_input(Input {
            position: 0,
            data: &data,
        });
        let tracks = demuxer
            .tracks()
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))?;
        if tracks.is_empty() {
            return Err(ContainerError::Mp4Codec(
                "MP4 container contains zero media tracks".to_string(),
            ));
        }
        Ok(Self { data, demuxer })
    }

    /// Opens an `.mp4` file from disk (bounded to 256 MiB for in-memory demuxing).
    pub fn open_file(path: &Path) -> ContainerResult<Self> {
        const MAX_OPEN_FILE_BYTES: u64 = 256 * 1024 * 1024;
        let meta = fs::metadata(path).map_err(|e| ContainerError::io(path, e))?;
        if meta.len() > MAX_OPEN_FILE_BYTES {
            return Err(ContainerError::InvalidArgument(format!(
                "MP4 file size {} exceeds in-memory demux ceiling {MAX_OPEN_FILE_BYTES}",
                meta.len()
            )));
        }
        let data = fs::read(path).map_err(|e| ContainerError::io(path, e))?;
        Self::from_bytes(data)
    }

    /// Returns parsed metadata summaries for all tracks in the MP4 file.
    pub fn tracks(&mut self) -> ContainerResult<Vec<DemuxedTrackSummary>> {
        let tracks = self
            .demuxer
            .tracks()
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))?;
        Ok(tracks
            .iter()
            .map(|t| DemuxedTrackSummary {
                track_id: t.track_id,
                kind: track_kind_label(t.kind).to_string(),
                timescale: t.timescale.get(),
                duration: t.duration,
            })
            .collect())
    }

    /// Seeks the demuxer playhead to `position` for instant frame-accurate scrubbing.
    pub fn seek(&mut self, position: Duration) -> ContainerResult<()> {
        self.demuxer
            .seek(position)
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))
    }

    /// Reads the next media sample in presentation order, or `None` at EOF.
    pub fn next_sample(&mut self) -> ContainerResult<Option<DemuxedSample>> {
        let Some(sample) = self
            .demuxer
            .next_sample()
            .map_err(|e| ContainerError::Mp4Codec(e.to_string()))?
        else {
            return Ok(None);
        };
        let start = usize::try_from(sample.data_offset)
            .map_err(|_| ContainerError::Mp4Codec("sample offset overflow".to_string()))?;
        let end = start.checked_add(sample.data_size).ok_or_else(|| {
            ContainerError::Mp4Codec("sample end offset overflow".to_string())
        })?;
        if end > self.data.len() {
            return Err(ContainerError::Mp4Codec(format!(
                "sample range {start}..{end} exceeds file size {}",
                self.data.len()
            )));
        }
        Ok(Some(DemuxedSample {
            track_id: sample.track.track_id,
            kind: track_kind_label(sample.track.kind).to_string(),
            keyframe: sample.keyframe,
            timestamp: sample.timestamp,
            duration: sample.duration,
            payload: self.data[start..end].to_vec(),
        }))
    }
}

fn track_kind_label(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Video => "video",
        TrackKind::Audio => "audio",
        TrackKind::Subtitle => "subtitle",
    }
}

/// Verifies `NonZeroU16` helper compatibility for external callers.
pub fn default_channel_count(channels: u16) -> ContainerResult<NonZeroU16> {
    NonZeroU16::new(channels)
        .ok_or_else(|| ContainerError::InvalidArgument("channels must be > 0".to_string()))
}
