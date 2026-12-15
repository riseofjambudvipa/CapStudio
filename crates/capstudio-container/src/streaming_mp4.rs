// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Zero-full-file-RAM streaming ISO BMFF (`.mp4`) muxer and demuxer (`shiguredo_mp4`).
//! Supports AV1 (`av01`/`av1C`), H.264 (`avc1`/`avcC`), Opus (`Opus`/`dOps`), and AAC-LC
//! (`mp4a`/`esds`) within the 128 MiB `MobileLowRam` memory budget.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::num::NonZeroU32;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use shiguredo_mp4::boxes::{
    AudioSampleEntryFields, Av01Box, Av1cBox, Avc1Box, AvccBox, DopsBox, EsdsBox, Mp4aBox,
    OpusBox, SampleEntry, VisualSampleEntryFields,
};
use shiguredo_mp4::demux::Mp4FileDemuxer;
use shiguredo_mp4::descriptors::{
    DecoderConfigDescriptor, DecoderSpecificInfo, EsDescriptor, SlConfigDescriptor,
};
use shiguredo_mp4::mux::{Mp4FileMuxer, Mp4FileMuxerOptions, Sample, estimate_maximum_moov_box_size};
use shiguredo_mp4::{FixedPointNumber, TrackKind, Uint};

use crate::error::{ContainerError, ContainerResult};

const MAX_METADATA_READ_BYTES: usize = 32 * 1024 * 1024;
const MAX_SAMPLE_PAYLOAD_BYTES: usize = 64 * 1024 * 1024;
const MAX_DEMUX_INPUT_STEPS: usize = 4096;

/// Video track codec specification for streaming MP4 muxing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoCodecSpec {
    /// AV1 video (`av01` + `av1C`) with optional Sequence Header OBU bytes.
    Av1 {
        #[doc = "Frame width in pixels (non-zero, even)."] width: u16,
        #[doc = "Frame height in pixels (non-zero, even)."] height: u16,
        #[doc = "AV1 sequence profile (`0..=7`)."] seq_profile: u8,
        #[doc = "AV1 sequence level index (`0..=31`)."] seq_level_idx_0: u8,
        #[doc = "Sequence Header OBU bytes embedded in `av1C.configOBUs`."] config_obus: Vec<u8>,
    },
    /// H.264 / AVC video (`avc1` + `avcC`) with SPS and PPS NAL units.
    H264 {
        #[doc = "Frame width in pixels (non-zero, even)."] width: u16,
        #[doc = "Frame height in pixels (non-zero, even)."] height: u16,
        #[doc = "H.264 `profile_idc` (`66` Baseline, `77` Main, `100` High)."] avc_profile_indication: u8,
        #[doc = "H.264 `constraint_set*_flag` compatibility byte."] profile_compatibility: u8,
        #[doc = "H.264 `level_idc` (e.g. `31` or `41`)."] avc_level_indication: u8,
        #[doc = "Non-empty list of SPS NAL units (`1..=31`)."] sps_list: Vec<Vec<u8>>,
        #[doc = "Non-empty list of PPS NAL units (`1..=255`)."] pps_list: Vec<Vec<u8>>,
    },
}

impl VideoCodecSpec {
    /// Validates video dimensions and codec-specific parameter sets.
    pub fn validate(&self) -> ContainerResult<()> {
        let (w, h) = match self {
            Self::Av1 { width, height, seq_profile, seq_level_idx_0, .. } => {
                if *seq_profile > 7 || *seq_level_idx_0 > 31 {
                    return Err(invalid_arg(format!("invalid AV1 profile/level: {seq_profile}/{seq_level_idx_0}")));
                }
                (*width, *height)
            }
            Self::H264 { width, height, sps_list, pps_list, .. } => {
                if sps_list.is_empty() || sps_list.len() > 31 || sps_list.iter().any(Vec::is_empty) {
                    return Err(invalid_arg("H.264 requires 1..=31 non-empty SPS NAL units"));
                }
                if pps_list.is_empty() || pps_list.len() > 255 || pps_list.iter().any(Vec::is_empty) {
                    return Err(invalid_arg("H.264 requires 1..=255 non-empty PPS NAL units"));
                }
                (*width, *height)
            }
        };
        if w == 0 || h == 0 || !w.is_multiple_of(2) || !h.is_multiple_of(2) {
            return Err(invalid_arg(format!("video dimensions must be non-zero even integers, got {w}x{h}")));
        }
        Ok(())
    }

    fn to_sample_entry(&self) -> SampleEntry {
        match self {
            Self::Av1 { width, height, seq_profile, seq_level_idx_0, config_obus } => SampleEntry::Av01(Av01Box {
                visual: default_visual_fields(*width, *height),
                av1c_box: Av1cBox {
                    seq_profile: Uint::new(*seq_profile), seq_level_idx_0: Uint::new(*seq_level_idx_0),
                    seq_tier_0: Uint::new(0), high_bitdepth: Uint::new(0), twelve_bit: Uint::new(0),
                    monochrome: Uint::new(0), chroma_subsampling_x: Uint::new(1),
                    chroma_subsampling_y: Uint::new(1), chroma_sample_position: Uint::new(0),
                    initial_presentation_delay_minus_one: None, config_obus: config_obus.clone(),
                },
                unknown_boxes: Vec::new(),
            }),
            Self::H264 {
                width, height, avc_profile_indication, profile_compatibility,
                avc_level_indication, sps_list, pps_list,
            } => {
                let ext = !matches!(avc_profile_indication, 66 | 77 | 88);
                SampleEntry::Avc1(Avc1Box {
                    visual: default_visual_fields(*width, *height),
                    avcc_box: AvccBox {
                        avc_profile_indication: *avc_profile_indication,
                        profile_compatibility: *profile_compatibility,
                        avc_level_indication: *avc_level_indication,
                        length_size_minus_one: Uint::new(3),
                        sps_list: sps_list.clone(), pps_list: pps_list.clone(),
                        chroma_format: ext.then_some(Uint::new(1)),
                        bit_depth_luma_minus8: ext.then_some(Uint::new(0)),
                        bit_depth_chroma_minus8: ext.then_some(Uint::new(0)),
                        sps_ext_list: Vec::new(),
                    },
                    unknown_boxes: Vec::new(),
                })
            }
        }
    }
}

/// Audio track codec specification for streaming MP4 muxing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioCodecSpec {
    /// Opus audio (`Opus` + `dOps`).
    Opus {
        #[doc = "Audio sample rate in Hz (e.g. `48_000`)."] sample_rate: u32,
        #[doc = "Channel count (`1..=8`)."] channel_count: u16,
    },
    /// AAC-LC audio (`mp4a` + `esds`) with ISO 14496-3 `AudioSpecificConfig`.
    AacLc {
        #[doc = "Audio sample rate in Hz (e.g. `48_000` or `44_100`)."] sample_rate: u32,
        #[doc = "Channel count (`1..=8`)."] channel_count: u16,
        #[doc = "Non-empty MPEG-4 `AudioSpecificConfig` bytes."] audio_specific_config: Vec<u8>,
    },
}

impl AudioCodecSpec {
    /// Returns the audio timescale (sample rate in Hz).
    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        match self { Self::Opus { sample_rate, .. } | Self::AacLc { sample_rate, .. } => *sample_rate }
    }

    /// Validates audio sample rate, channel count, and codec descriptor payload.
    pub fn validate(&self) -> ContainerResult<()> {
        let (rate, ch) = match self {
            Self::Opus { sample_rate, channel_count } => (*sample_rate, *channel_count),
            Self::AacLc { sample_rate, channel_count, audio_specific_config } => {
                if audio_specific_config.is_empty() { return Err(invalid_arg("AAC-LC requires non-empty audio_specific_config")); }
                (*sample_rate, *channel_count)
            }
        };
        if rate == 0 || ch == 0 || ch > 8 { return Err(invalid_arg(format!("invalid audio config: {rate} Hz, {ch} ch"))); }
        Ok(())
    }

    fn to_sample_entry(&self) -> SampleEntry {
        match self {
            Self::Opus { sample_rate, channel_count } => SampleEntry::Opus(OpusBox {
                audio: default_audio_fields(*sample_rate, *channel_count),
                dops_box: DopsBox { output_channel_count: u8::try_from(*channel_count).unwrap_or(2), pre_skip: 312, input_sample_rate: *sample_rate, output_gain: 0 },
                unknown_boxes: Vec::new(),
            }),
            Self::AacLc { sample_rate, channel_count, audio_specific_config } => SampleEntry::Mp4a(Mp4aBox {
                audio: default_audio_fields(*sample_rate, *channel_count),
                esds_box: EsdsBox {
                    es: EsDescriptor {
                        es_id: EsDescriptor::MIN_ES_ID, stream_priority: EsDescriptor::LOWEST_STREAM_PRIORITY,
                        depends_on_es_id: None, url_string: None, ocr_es_id: None,
                        dec_config_descr: DecoderConfigDescriptor {
                            object_type_indication: DecoderConfigDescriptor::OBJECT_TYPE_INDICATION_AUDIO_ISO_IEC_14496_3,
                            stream_type: DecoderConfigDescriptor::STREAM_TYPE_AUDIO, up_stream: DecoderConfigDescriptor::UP_STREAM_FALSE,
                            buffer_size_db: Uint::new(0), max_bitrate: 192_000, avg_bitrate: 128_000,
                            dec_specific_info: Some(DecoderSpecificInfo { payload: audio_specific_config.clone() }),
                        },
                        sl_config_descr: SlConfigDescriptor,
                    },
                },
                unknown_boxes: Vec::new(),
            }),
        }
    }
}

/// Configuration for [`StreamingMp4Writer`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamingMp4Config {
    #[doc = "Optional video track codec specification."] pub video: Option<VideoCodecSpec>,
    #[doc = "Video timescale in ticks per second (`> 0` when `video` is `Some`)."] pub video_timescale: u32,
    #[doc = "Optional audio track codec specification."] pub audio: Option<AudioCodecSpec>,
    #[doc = "Estimated video sample count for faststart `moov` reservation."] pub expected_video_samples: usize,
    #[doc = "Estimated audio sample count for faststart `moov` reservation."] pub expected_audio_samples: usize,
}

impl StreamingMp4Config {
    /// Validates track presence, timescales, and codec configurations.
    pub fn validate(&self) -> ContainerResult<()> {
        if self.video.is_none() && self.audio.is_none() { return Err(invalid_arg("StreamingMp4Config requires at least one track")); }
        if let Some(video) = &self.video {
            video.validate()?;
            if self.video_timescale == 0 { return Err(invalid_arg("video_timescale must be > 0")); }
        }
        if let Some(audio) = &self.audio { audio.validate()?; }
        Ok(())
    }
}

/// Encoded video sample passed to [`StreamingMp4Writer::push_video_sample`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingVideoSample {
    #[doc = "Sample duration in `video_timescale` ticks."] pub duration_ticks: u32,
    #[doc = "Whether this frame is a random-access keyframe (IDR/sync sample)."] pub keyframe: bool,
    #[doc = "Optional `ctts` composition time offset (`video_timescale` ticks) for B-frame reordering."] pub composition_time_offset: Option<i64>,
    #[doc = "Raw encoded frame bytes written directly into `mdat`."] pub payload: Vec<u8>,
}

/// Encoded audio sample passed to [`StreamingMp4Writer::push_audio_sample`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingAudioSample {
    #[doc = "Sample duration in audio sample-rate ticks."] pub duration_ticks: u32,
    #[doc = "Raw encoded audio packet bytes written directly into `mdat`."] pub payload: Vec<u8>,
}

/// Demuxed track and codec metadata exposed by [`StreamingMp4Reader`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamingTrackSummary {
    #[doc = "ISO BMFF track identifier (`tkhd.track_id`)."] pub track_id: u32,
    #[doc = "`\"video\"`, `\"audio\"`, or `\"subtitle\"`."] pub kind: String,
    #[doc = "Four-character codec identifier (`\"av01\"`, `\"avc1\"`, `\"Opus\"`, `\"mp4a\"`)."] pub codec: String,
    #[doc = "Track timescale in ticks per second."] pub timescale: u32,
    #[doc = "Track duration in `timescale` ticks."] pub duration: u64,
    #[doc = "Track duration converted to milliseconds."] pub duration_ms: u64,
    #[doc = "Video width in pixels (if visual track)."] pub width: Option<u16>,
    #[doc = "Video height in pixels (if visual track)."] pub height: Option<u16>,
    #[doc = "Audio sample rate in Hz (if audio track)."] pub audio_sample_rate: Option<u32>,
    #[doc = "Audio channel count (if audio track)."] pub audio_channels: Option<u16>,
    #[doc = "Codec config bytes (`av1C.config_obus`, `AudioSpecificConfig`, or first H.264 SPS)."] pub codec_config: Vec<u8>,
}

/// Single media sample streamed on demand from [`StreamingMp4Reader`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingDemuxedSample {
    #[doc = "Track identifier owning this sample."] pub track_id: u32,
    #[doc = "`\"video\"`, `\"audio\"`, or `\"subtitle\"`."] pub kind: String,
    #[doc = "Whether this sample is a random-access keyframe."] pub keyframe: bool,
    #[doc = "Decode timestamp in track `timescale` ticks."] pub timestamp: u64,
    #[doc = "Sample duration in track `timescale` ticks."] pub duration: u32,
    #[doc = "Optional `ctts` composition time offset (`PTS = timestamp + composition_time_offset`)."] pub composition_time_offset: Option<i64>,
    #[doc = "Absolute byte offset of this sample inside the MP4 stream."] pub data_offset: u64,
    #[doc = "Raw sample payload bytes read directly from disk/stream."] pub payload: Vec<u8>,
}

/// Streaming ISO BMFF `.mp4` writer that streams `mdat` payloads directly to `W` (zero full-file RAM buffer).
pub struct StreamingMp4Writer<W: Write + Seek> {
    writer: W, config: StreamingMp4Config, muxer: Mp4FileMuxer,
    current_offset: u64, video_entry_written: bool, audio_entry_written: bool,
}

impl StreamingMp4Writer<BufWriter<File>> {
    /// Creates a new `.mp4` file at `path` (creating parent directories if needed) for streaming writes.
    pub fn create_file(path: &Path, config: StreamingMp4Config) -> ContainerResult<Self> {
        if let Some(parent) = path.parent() && !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| ContainerError::io(parent, e))?;
        }
        Self::new(BufWriter::new(File::create(path).map_err(|e| ContainerError::io(path, e))?), config)
    }
}

impl<W: Write + Seek> StreamingMp4Writer<W> {
    /// Creates a new streaming MP4 writer wrapping any `Write + Seek` destination.
    pub fn new(mut writer: W, config: StreamingMp4Config) -> ContainerResult<Self> {
        config.validate()?;
        let mut counts = Vec::with_capacity(2);
        if config.video.is_some() { counts.push(config.expected_video_samples.max(1)); }
        if config.audio.is_some() { counts.push(config.expected_audio_samples.max(1)); }
        let options = Mp4FileMuxerOptions { reserved_moov_box_size: estimate_maximum_moov_box_size(&counts), ..Default::default() };
        let muxer = Mp4FileMuxer::with_options(options).map_err(codec_err)?;
        let initial_len = {
            let initial = muxer.initial_boxes_bytes();
            writer.write_all(initial).map_err(stream_io)?;
            initial.len() as u64
        };
        Ok(Self { writer, config, muxer, current_offset: initial_len, video_entry_written: false, audio_entry_written: false })
    }

    /// Streams one encoded video sample directly to `W` and registers its sample table entry.
    pub fn push_video_sample(&mut self, sample: &StreamingVideoSample) -> ContainerResult<()> {
        let spec = self.config.video.as_ref().ok_or_else(|| invalid_arg("video track not configured"))?;
        let ts = NonZeroU32::new(self.config.video_timescale).ok_or_else(|| invalid_arg("zero video_timescale"))?;
        let entry = if self.video_entry_written { None } else { self.video_entry_written = true; Some(spec.to_sample_entry()) };
        self.write_sample(TrackKind::Video, entry, sample.keyframe, ts, sample.duration_ticks, sample.composition_time_offset, &sample.payload)
    }

    /// Streams one encoded audio sample directly to `W` and registers its sample table entry.
    pub fn push_audio_sample(&mut self, sample: &StreamingAudioSample) -> ContainerResult<()> {
        let spec = self.config.audio.as_ref().ok_or_else(|| invalid_arg("audio track not configured"))?;
        let ts = NonZeroU32::new(spec.sample_rate()).ok_or_else(|| invalid_arg("zero audio sample_rate"))?;
        let entry = if self.audio_entry_written { None } else { self.audio_entry_written = true; Some(spec.to_sample_entry()) };
        self.write_sample(TrackKind::Audio, entry, true, ts, sample.duration_ticks, None, &sample.payload)
    }

    #[allow(clippy::too_many_arguments)]
    fn write_sample(
        &mut self, track_kind: TrackKind, sample_entry: Option<SampleEntry>, keyframe: bool,
        timescale: NonZeroU32, duration: u32, composition_time_offset: Option<i64>, payload: &[u8],
    ) -> ContainerResult<()> {
        if payload.is_empty() || duration == 0 { return Err(invalid_arg("sample must have non-empty payload and duration_ticks > 0")); }
        let data_offset = self.current_offset;
        self.writer.write_all(payload).map_err(stream_io)?;
        self.current_offset = self.current_offset.checked_add(payload.len() as u64)
            .ok_or_else(|| ContainerError::Mp4Codec("MP4 stream offset overflow".into()))?;
        self.muxer.append_sample(&Sample {
            track_kind, sample_entry, keyframe, timescale, duration, composition_time_offset,
            data_offset, data_size: payload.len(), encryption_info: None,
        }).map_err(codec_err)
    }

    /// Writes finalized `moov`/`mdat` headers in place and flushes `W`, returning total file bytes.
    pub fn finalize(mut self) -> ContainerResult<u64> {
        if !self.video_entry_written && !self.audio_entry_written { return Err(invalid_arg("cannot finalize MP4 with zero media samples")); }
        let finalized = self.muxer.finalize().map_err(codec_err)?;
        let mut total_bytes = self.current_offset;
        for (offset, bytes) in finalized.offset_and_bytes_pairs() {
            self.writer.seek(SeekFrom::Start(offset)).map_err(stream_io)?;
            self.writer.write_all(bytes).map_err(stream_io)?;
            total_bytes = total_bytes.max(offset.saturating_add(bytes.len() as u64));
        }
        self.writer.flush().map_err(stream_io)?;
        Ok(total_bytes)
    }
}

/// Streaming ISO BMFF `.mp4` reader that parses `ftyp`/`moov` incrementally and reads individual
/// sample payloads on demand via `seek` + `read_exact` (zero full-file RAM load).
pub struct StreamingMp4Reader<R: Read + Seek> {
    reader: R, file_len: u64, demuxer: Mp4FileDemuxer, tracks: Vec<StreamingTrackSummary>,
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
        if file_len < 16 { return Err(ContainerError::Mp4Codec("MP4 stream too short to contain valid boxes".into())); }
        let mut demuxer = Mp4FileDemuxer::new();
        for _ in 0..MAX_DEMUX_INPUT_STEPS {
            let Some(req) = demuxer.required_input() else { break };
            if req.position >= file_len {
                return Err(ContainerError::Mp4Codec(format!("MP4 offset {} beyond stream length {file_len}", req.position)));
            }
            let remaining = file_len - req.position;
            let read_len = match req.size {
                Some(n) if (n as u64) <= remaining => n,
                Some(n) => return Err(ContainerError::Mp4Codec(format!("truncated MP4 box: needed {n}, left {remaining}"))),
                None => usize::try_from(remaining).map_err(|_| ContainerError::Mp4Codec("MP4 box exceeds memory limit".into()))?,
            };
            if read_len > MAX_METADATA_READ_BYTES {
                return Err(ContainerError::Mp4Codec(format!("MP4 metadata read ({read_len} B) exceeds 32 MiB cap")));
            }
            reader.seek(SeekFrom::Start(req.position)).map_err(stream_io)?;
            let mut buf = vec![0_u8; read_len];
            reader.read_exact(&mut buf).map_err(stream_io)?;
            demuxer.handle_input(req.to_input(&buf));
        }
        if demuxer.required_input().is_some() { return Err(ContainerError::Mp4Codec("MP4 metadata scan exceeded step limit".into())); }
        let tracks = extract_track_summaries(&mut demuxer)?;
        Ok(Self { reader, file_len, demuxer, tracks })
    }

    /// Returns parsed track and codec summaries discovered in `moov`.
    #[must_use]
    pub fn tracks(&self) -> &[StreamingTrackSummary] { &self.tracks }
    /// Returns total byte length of the underlying MP4 stream.
    #[must_use]
    pub fn file_size_bytes(&self) -> u64 { self.file_len }
    /// Seeks all tracks to `position`.
    pub fn seek(&mut self, position: Duration) -> ContainerResult<()> { self.demuxer.seek(position).map_err(codec_err) }
    /// Seeks all tracks to `position_ms` milliseconds from the start of the timeline.
    pub fn seek_to_ms(&mut self, position_ms: u64) -> ContainerResult<()> { self.seek(Duration::from_millis(position_ms)) }

    /// Streams the next sample payload on demand via `seek` + `read_exact`, or returns `None` at EOF.
    pub fn next_sample(&mut self) -> ContainerResult<Option<StreamingDemuxedSample>> {
        let Some(sample) = self.demuxer.next_sample().map_err(codec_err)? else { return Ok(None) };
        if sample.data_size > MAX_SAMPLE_PAYLOAD_BYTES {
            return Err(ContainerError::Mp4Codec(format!("sample size {} exceeds 64 MiB cap", sample.data_size)));
        }
        let end = sample.data_offset.checked_add(sample.data_size as u64)
            .ok_or_else(|| ContainerError::Mp4Codec("sample offset overflow".into()))?;
        if end > self.file_len {
            return Err(ContainerError::Mp4Codec(format!("sample range {}..{end} exceeds stream length {}", sample.data_offset, self.file_len)));
        }
        self.reader.seek(SeekFrom::Start(sample.data_offset)).map_err(stream_io)?;
        let mut payload = vec![0_u8; sample.data_size];
        self.reader.read_exact(&mut payload).map_err(stream_io)?;
        Ok(Some(StreamingDemuxedSample {
            track_id: sample.track.track_id, kind: track_kind_str(sample.track.kind).to_string(),
            keyframe: sample.keyframe, timestamp: sample.timestamp, duration: sample.duration,
            composition_time_offset: sample.composition_time_offset, data_offset: sample.data_offset, payload,
        }))
    }
}

fn extract_track_summaries(demuxer: &mut Mp4FileDemuxer) -> ContainerResult<Vec<StreamingTrackSummary>> {
    let raw_tracks = demuxer.tracks().map_err(codec_err)?;
    if raw_tracks.is_empty() { return Err(ContainerError::Mp4Codec("MP4 container contains zero media tracks".into())); }
    let mut map: HashMap<u32, StreamingTrackSummary> = HashMap::with_capacity(raw_tracks.len());
    let mut order: Vec<u32> = Vec::with_capacity(raw_tracks.len());
    for t in raw_tracks {
        let ts = t.timescale.get();
        let duration_ms = u64::try_from(u128::from(t.duration) * 1_000 / u128::from(ts)).unwrap_or(u64::MAX);
        order.push(t.track_id);
        map.insert(t.track_id, StreamingTrackSummary {
            track_id: t.track_id, kind: track_kind_str(t.kind).to_string(), codec: "unknown".into(),
            timescale: ts, duration: t.duration, duration_ms,
            width: None, height: None, audio_sample_rate: None, audio_channels: None, codec_config: Vec::new(),
        });
    }
    let mut remaining = map.len();
    while remaining > 0 {
        let Some(sample) = demuxer.next_sample().map_err(codec_err)? else { break };
        if let Some(entry) = sample.sample_entry && let Some(s) = map.get_mut(&sample.track.track_id) && s.codec == "unknown" {
            apply_sample_entry(s, entry);
            remaining -= 1;
        }
    }
    demuxer.seek(Duration::ZERO).map_err(codec_err)?;
    Ok(order.into_iter().filter_map(|id| map.remove(&id)).collect())
}

fn apply_sample_entry(s: &mut StreamingTrackSummary, entry: &SampleEntry) {
    match entry {
        SampleEntry::Av01(b) => (s.codec, s.width, s.height, s.codec_config) = ("av01".into(), Some(b.visual.width), Some(b.visual.height), b.av1c_box.config_obus.clone()),
        SampleEntry::Avc1(b) => (s.codec, s.width, s.height, s.codec_config) = ("avc1".into(), Some(b.visual.width), Some(b.visual.height), b.avcc_box.sps_list.first().cloned().unwrap_or_default()),
        SampleEntry::Opus(b) => (s.codec, s.audio_sample_rate, s.audio_channels) = ("Opus".into(), Some(b.dops_box.input_sample_rate), Some(b.audio.channelcount)),
        SampleEntry::Mp4a(b) => {
            (s.codec, s.audio_sample_rate, s.audio_channels) = ("mp4a".into(), Some(u32::from(b.audio.samplerate.integer)), Some(b.audio.channelcount));
            s.codec_config = b.esds_box.es.dec_config_descr.dec_specific_info.as_ref().map(|d| d.payload.clone()).unwrap_or_default();
        }
        SampleEntry::Hev1(b) => (s.codec, s.width, s.height) = ("hev1".into(), Some(b.visual.width), Some(b.visual.height)),
        SampleEntry::Hvc1(b) => (s.codec, s.width, s.height) = ("hvc1".into(), Some(b.visual.width), Some(b.visual.height)),
        SampleEntry::Vp08(b) => (s.codec, s.width, s.height) = ("vp08".into(), Some(b.visual.width), Some(b.visual.height)),
        SampleEntry::Vp09(b) => (s.codec, s.width, s.height) = ("vp09".into(), Some(b.visual.width), Some(b.visual.height)),
        SampleEntry::Flac(b) => (s.codec, s.audio_sample_rate, s.audio_channels) = ("fLaC".into(), Some(u32::from(b.audio.samplerate.integer)), Some(b.audio.channelcount)),
        _ => s.codec = "other".into(),
    }
}

fn default_visual_fields(width: u16, height: u16) -> VisualSampleEntryFields {
    VisualSampleEntryFields {
        data_reference_index: VisualSampleEntryFields::DEFAULT_DATA_REFERENCE_INDEX, width, height,
        horizresolution: VisualSampleEntryFields::DEFAULT_HORIZRESOLUTION, vertresolution: VisualSampleEntryFields::DEFAULT_VERTRESOLUTION,
        frame_count: VisualSampleEntryFields::DEFAULT_FRAME_COUNT, compressorname: VisualSampleEntryFields::NULL_COMPRESSORNAME,
        depth: VisualSampleEntryFields::DEFAULT_DEPTH,
    }
}

fn default_audio_fields(sample_rate: u32, channelcount: u16) -> AudioSampleEntryFields {
    AudioSampleEntryFields {
        data_reference_index: AudioSampleEntryFields::DEFAULT_DATA_REFERENCE_INDEX, channelcount,
        samplesize: AudioSampleEntryFields::DEFAULT_SAMPLESIZE,
        samplerate: FixedPointNumber::new(u16::try_from(sample_rate).unwrap_or(48_000), 0),
    }
}

fn track_kind_str(kind: TrackKind) -> &'static str {
    match kind { TrackKind::Video => "video", TrackKind::Audio => "audio", TrackKind::Subtitle => "subtitle" }
}
fn invalid_arg(msg: impl Into<String>) -> ContainerError { ContainerError::InvalidArgument(msg.into()) }
fn codec_err(err: impl std::fmt::Display) -> ContainerError { ContainerError::Mp4Codec(err.to_string()) }
fn stream_io(err: std::io::Error) -> ContainerError { ContainerError::io("<stream>", err) }
