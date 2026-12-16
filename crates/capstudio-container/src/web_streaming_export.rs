// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust `wasm32`-ready streaming fMP4 (`shiguredo_mp4`) segment muxer,
//! browser capability negotiator, and OPFS checkpoint manifest writer.

use std::num::NonZeroU32;
use capstudio_api::RationalTime;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use shiguredo_mp4::boxes::{
    AudioSampleEntryFields, Av01Box, Av1cBox, Avc1Box, AvccBox, DopsBox, EsdsBox, Mp4aBox,
    OpusBox, SampleEntry, VisualSampleEntryFields,
};
use shiguredo_mp4::descriptors::{
    DecoderConfigDescriptor, DecoderSpecificInfo, EsDescriptor, SlConfigDescriptor,
};
use shiguredo_mp4::mux::{Fmp4SegmentMuxer, Sample, SegmentMuxerOptions};
use shiguredo_mp4::{FixedPointNumber, TrackKind, Uint};
use crate::error::{ContainerError, ContainerResult};
use crate::streaming_mp4::{AudioCodecSpec, VideoCodecSpec};

const MAX_OPFS_FILENAME_LEN: usize = 128;
const MAX_WEB_EXPORT_WIDTH: u16 = 7680;
const MAX_WEB_EXPORT_HEIGHT: u16 = 4320;
const MAX_SAMPLE_BYTES: usize = 32 * 1024 * 1024;

/// Supported web browser families for WebGPU/WebCodecs/OPFS capability negotiation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrowserFamily {
    #[doc = "Chromium-based browser (Chrome, Edge, Brave)."] Chromium,
    #[doc = "Apple Safari 26+ with WebGPU, WebCodecs, and Worker OPFS."] Safari26Plus,
    #[doc = "Mozilla Firefox on Android."] FirefoxAndroid,
    #[doc = "Mozilla Firefox on desktop."] FirefoxDesktop,
    #[doc = "Unrecognized browser engine."] Unknown,
}

/// Negotiated browser execution pipeline for streaming export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebExecutionMode {
    #[doc = "WebGPU + WebCodecs + Dedicated Worker + OPFS sync handle."] WebGpuWorkerOpfs,
    #[doc = "WebGL2 + WebCodecs + Dedicated Worker + OPFS sync handle."] WebGl2WorkerOpfs,
    #[doc = "Single-threaded WASM SIMD fallback when COOP/COEP or WebCodecs is absent."] SingleThreadWasmSimdFallback,
}

/// Runtime browser capabilities probed from the web host or dedicated worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebExportCapabilities {
    #[doc = "Detected browser family."] pub browser_family: BrowserFamily,
    #[doc = "Detected browser major version."] pub browser_major_version: u32,
    #[doc = "Whether `navigator.gpu` WebGPU adapter is available."] pub has_webgpu: bool,
    #[doc = "Whether a WebGL2 context can be created."] pub has_webgl2: bool,
    #[doc = "Whether WebCodecs `VideoEncoder` is available."] pub has_webcodecs_video_encoder: bool,
    #[doc = "Whether WebCodecs `AudioEncoder` is available."] pub has_webcodecs_audio_encoder: bool,
    #[doc = "Whether `OffscreenCanvas` is supported inside workers."] pub has_offscreen_canvas: bool,
    #[doc = "Whether OPFS `createSyncAccessHandle()` is supported."] pub has_opfs_sync_access_handle: bool,
    #[doc = "Whether `crossOriginIsolated` (COOP/COEP) is active."] pub cross_origin_isolated: bool,
    #[doc = "Whether `SharedArrayBuffer` is exposed."] pub has_shared_array_buffer: bool,
    #[doc = "Whether WebAssembly 128-bit SIMD is supported."] pub has_wasm_simd: bool,
    #[doc = "Maximum supported hardware encode width."] pub max_encoded_width: u16,
    #[doc = "Maximum supported hardware encode height."] pub max_encoded_height: u16,
}

impl WebExportCapabilities {
    /// Canonical capability profile for modern Chromium desktop with COOP/COEP enabled.
    #[must_use]
    pub fn chromium_full() -> Self {
        Self {
            browser_family: BrowserFamily::Chromium, browser_major_version: 134, has_webgpu: true,
            has_webgl2: true, has_webcodecs_video_encoder: true, has_webcodecs_audio_encoder: true,
            has_offscreen_canvas: true, has_opfs_sync_access_handle: true, cross_origin_isolated: true,
            has_shared_array_buffer: true, has_wasm_simd: true, max_encoded_width: 3840, max_encoded_height: 2160,
        }
    }
    /// Canonical capability profile for Safari 26+ with WebGPU, WebCodecs, and Worker OPFS.
    #[must_use]
    pub fn safari_26_plus() -> Self {
        Self { browser_family: BrowserFamily::Safari26Plus, browser_major_version: 26, ..Self::chromium_full() }
    }
    /// Canonical capability profile for Firefox Android (WebGL2 + OPFS + optional WebCodecs/COOP).
    #[must_use]
    pub fn firefox_android(has_webcodecs: bool, cross_origin_isolated: bool) -> Self {
        Self {
            browser_family: BrowserFamily::FirefoxAndroid, browser_major_version: 136, has_webgpu: false,
            has_webgl2: true, has_webcodecs_video_encoder: has_webcodecs, has_webcodecs_audio_encoder: has_webcodecs,
            has_offscreen_canvas: true, has_opfs_sync_access_handle: true, cross_origin_isolated,
            has_shared_array_buffer: cross_origin_isolated, has_wasm_simd: true,
            max_encoded_width: 1920, max_encoded_height: 1080,
        }
    }
}

/// Deterministic negotiation outcome for a browser's streaming export pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserProbeResult {
    #[doc = "Selected execution pipeline tier."] pub mode: WebExecutionMode,
    #[doc = "Echoed browser family from capability probe."] pub browser_family: BrowserFamily,
    #[doc = "Whether OPFS `createSyncAccessHandle()` is used."] pub uses_opfs_sync_handle: bool,
    #[doc = "Whether WebCodecs hardware encoding is active."] pub uses_webcodecs_hardware: bool,
    #[doc = "Whether single-threaded WASM SIMD fallback is active."] pub requires_single_thread_fallback: bool,
    #[doc = "Preferred WebCodecs video codec string."] pub preferred_video_codec: String,
    #[doc = "Preferred WebCodecs audio codec string."] pub preferred_audio_codec: String,
    #[doc = "Human-readable reason when degraded from `WebGpuWorkerOpfs`."] pub fallback_reason: Option<String>,
}

impl BrowserProbeResult {
    /// Negotiates the safest high-performance execution mode for the given capabilities.
    #[must_use]
    pub fn negotiate(caps: &WebExportCapabilities) -> Self {
        let safari = caps.browser_family == BrowserFamily::Safari26Plus;
        let video_codec = if safari { "avc1.640028" } else { "av01.0.08M.08" }.to_string();
        let audio_codec = if safari { "mp4a.40.2" } else { "opus" }.to_string();
        let build = |mode, opfs, hw, st, vc: String, reason: Option<&str>| Self {
            mode, browser_family: caps.browser_family, uses_opfs_sync_handle: opfs,
            uses_webcodecs_hardware: hw, requires_single_thread_fallback: st,
            preferred_video_codec: vc, preferred_audio_codec: audio_codec.clone(),
            fallback_reason: reason.map(str::to_string),
        };
        if !(caps.cross_origin_isolated && caps.has_shared_array_buffer) {
            return build(WebExecutionMode::SingleThreadWasmSimdFallback, false, false, true, "avc1.42001f".into(),
                Some("COOP/COEP crossOriginIsolated or SharedArrayBuffer unavailable; using single-threaded WASM SIMD fallback"));
        }
        if !(caps.has_offscreen_canvas && caps.has_opfs_sync_access_handle && caps.has_webcodecs_video_encoder) {
            return build(WebExecutionMode::SingleThreadWasmSimdFallback, false, false, true, "avc1.42001f".into(),
                Some("WebCodecs VideoEncoder, OffscreenCanvas, or OPFS sync access unavailable; using single-threaded WASM SIMD fallback"));
        }
        if caps.has_webgpu { return build(WebExecutionMode::WebGpuWorkerOpfs, true, true, false, video_codec, None); }
        if caps.has_webgl2 {
            return build(WebExecutionMode::WebGl2WorkerOpfs, true, true, false, video_codec,
                Some("WebGPU adapter unavailable; using WebGL2 + WebCodecs + OPFS worker pipeline"));
        }
        build(WebExecutionMode::SingleThreadWasmSimdFallback, false, false, true, "avc1.42001f".into(),
            Some("Neither WebGPU nor WebGL2 context available; using single-threaded WASM SIMD fallback"))
    }
}

/// Media track kind for streaming fMP4 samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebTrackKind {
    #[doc = "Video elementary stream sample."] Video,
    #[doc = "Audio elementary stream sample."] Audio,
}

/// Configuration for [`Fmp4SegmentStreamWriter`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebFmp4StreamConfig {
    #[doc = "Sanitized single-component OPFS output filename."] pub output_filename: String,
    #[doc = "Video track codec specification."] pub video: VideoCodecSpec,
    #[doc = "Optional audio track codec specification."] pub audio: Option<AudioCodecSpec>,
    #[doc = "Video track timescale in ticks per second."] pub video_timescale: u32,
    #[doc = "Target media segment duration in milliseconds."] pub target_segment_duration_ms: u32,
}

impl WebFmp4StreamConfig {
    /// Validates output filename, codec specifications, dimensions, and timing parameters.
    pub fn validate(&self) -> ContainerResult<()> {
        validate_opfs_filename(&self.output_filename)?;
        self.video.validate()?;
        let (w, h) = match &self.video {
            VideoCodecSpec::Av1 { width, height, .. } | VideoCodecSpec::H264 { width, height, .. } => (*width, *height),
        };
        if w > MAX_WEB_EXPORT_WIDTH || h > MAX_WEB_EXPORT_HEIGHT {
            return Err(invalid_arg(format!("dimensions {w}x{h} exceed limit {MAX_WEB_EXPORT_WIDTH}x{MAX_WEB_EXPORT_HEIGHT}")));
        }
        if let Some(audio) = &self.audio { audio.validate()?; }
        if self.video_timescale == 0 || self.target_segment_duration_ms == 0 {
            return Err(invalid_arg("video_timescale and target_segment_duration_ms must be non-zero"));
        }
        Ok(())
    }
}

/// Single encoded video or audio sample with exact [`RationalTime`] timestamps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebEncodedSample {
    #[doc = "Target track kind (`Video` or `Audio`)."] pub track_kind: WebTrackKind,
    #[doc = "Exact presentation timestamp (`>= 0`)."] pub pts: RationalTime,
    #[doc = "Exact decode timestamp (`>= 0`)."] pub dts: RationalTime,
    #[doc = "Exact sample duration (`> 0`)."] pub duration: RationalTime,
    #[doc = "Whether this sample is a random-access keyframe."] pub keyframe: bool,
    #[doc = "Encoded bitstream payload bytes (non-empty)."] pub payload: Vec<u8>,
}

/// Metadata checkpoint recorded for a single flushed fMP4 media segment in OPFS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpfsSegmentCheckpoint {
    #[doc = "One-based segment sequence number."] pub sequence_number: u32,
    #[doc = "Cumulative byte offset within the OPFS media stream."] pub byte_offset: u64,
    #[doc = "Byte length of this `moof` + `mdat` segment."] pub byte_length: u64,
    #[doc = "Lowercase hex SHA-256 digest of the segment bytes."] pub sha256_hex: String,
    #[doc = "Number of encoded samples contained in this segment."] pub sample_count: usize,
    #[doc = "Earliest sample PTS in this segment."] pub start_pts: RationalTime,
    #[doc = "Total duration of samples in this segment."] pub duration: RationalTime,
}

/// Serializable OPFS checkpoint manifest tracking crash-resilient web segment commits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpfsCheckpointManifest {
    #[doc = "Sanitized OPFS target filename."] pub output_filename: String,
    #[doc = "Total media bytes committed across all segments."] pub total_media_bytes: u64,
    #[doc = "Ordered list of committed segment checkpoints."] pub segments: Vec<OpfsSegmentCheckpoint>,
}

/// Flushed fMP4 media segment (`moof` + `mdat`) ready for OPFS `createSyncAccessHandle().write()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlushedMediaSegment {
    #[doc = "One-based media segment sequence number."] pub sequence_number: u32,
    #[doc = "Complete ISO-BMFF `moof` + `mdat` bytes."] pub bytes: Vec<u8>,
    #[doc = "Lowercase hex SHA-256 digest of `bytes`."] pub sha256_hex: String,
    #[doc = "Total sample count muxed into this segment."] pub sample_count: usize,
    #[doc = "Earliest presentation timestamp in the segment."] pub start_pts: RationalTime,
    #[doc = "Accumulated duration of the segment."] pub duration: RationalTime,
}

struct QueuedSample {
    pts: RationalTime, duration: RationalTime, duration_ticks: u32,
    cto_ticks: Option<i64>, keyframe: bool, payload: Vec<u8>,
}

/// Pure-Rust `wasm32`-ready fMP4 segment stream writer backed by `shiguredo_mp4::mux::Fmp4SegmentMuxer`.
pub struct Fmp4SegmentStreamWriter {
    config: WebFmp4StreamConfig, muxer: Fmp4SegmentMuxer,
    video_entry: SampleEntry, audio_entry: Option<SampleEntry>,
    video_timescale: NonZeroU32, audio_timescale: Option<NonZeroU32>,
    pending_video: Vec<QueuedSample>, pending_audio: Vec<QueuedSample>,
    last_video_dts_ticks: Option<i64>, last_audio_dts_ticks: Option<i64>,
    next_sequence_number: u32, manifest: OpfsCheckpointManifest,
}

impl Fmp4SegmentStreamWriter {
    /// Creates a validated streaming fMP4 segment writer.
    pub fn new(config: WebFmp4StreamConfig) -> ContainerResult<Self> {
        config.validate()?;
        let video_timescale = NonZeroU32::new(config.video_timescale)
            .ok_or_else(|| invalid_arg("video_timescale must be non-zero"))?;
        let audio_timescale = config.audio.as_ref().map(|a| NonZeroU32::new(a.sample_rate())
            .ok_or_else(|| invalid_arg("audio sample_rate must be non-zero"))).transpose()?;
        let video_entry = build_video_sample_entry(&config.video);
        let audio_entry = config.audio.as_ref().map(build_audio_sample_entry);
        let muxer = Fmp4SegmentMuxer::with_options(SegmentMuxerOptions::default())
            .map_err(|err| ContainerError::Mp4Codec(err.to_string()))?;
        let manifest = OpfsCheckpointManifest {
            output_filename: config.output_filename.clone(), total_media_bytes: 0, segments: Vec::new(),
        };
        Ok(Self {
            config, muxer, video_entry, audio_entry, video_timescale, audio_timescale,
            pending_video: Vec::new(), pending_audio: Vec::new(),
            last_video_dts_ticks: None, last_audio_dts_ticks: None, next_sequence_number: 1, manifest,
        })
    }

    /// Queues an encoded video or audio sample with exact [`RationalTime`] PTS/DTS validation.
    pub fn push_sample(&mut self, sample: WebEncodedSample) -> ContainerResult<()> {
        if sample.payload.is_empty() || sample.payload.len() > MAX_SAMPLE_BYTES {
            return Err(invalid_arg(format!("sample payload size {} out of range", sample.payload.len())));
        }
        if sample.pts.is_negative() || sample.dts.is_negative() || !sample.duration.is_positive() {
            return Err(invalid_arg("sample pts/dts must be non-negative and duration positive"));
        }
        let (timescale, last_dts) = match sample.track_kind {
            WebTrackKind::Video => (self.video_timescale.get(), &mut self.last_video_dts_ticks),
            WebTrackKind::Audio => (
                self.audio_timescale.ok_or_else(|| invalid_arg("audio track not configured"))?.get(),
                &mut self.last_audio_dts_ticks,
            ),
        };
        let pts_ticks = rational_to_ticks_i64(sample.pts, timescale)?;
        let dts_ticks = rational_to_ticks_i64(sample.dts, timescale)?;
        let duration_ticks = u32::try_from(rational_to_ticks_i64(sample.duration, timescale)?)
            .ok().filter(|&v| v > 0).ok_or_else(|| invalid_arg("invalid sample duration ticks"))?;
        if let Some(prev_dts) = *last_dts && dts_ticks < prev_dts {
            return Err(invalid_arg(format!("non-monotonic DTS: {dts_ticks} < {prev_dts}")));
        }
        *last_dts = Some(dts_ticks);
        let cto = pts_ticks.checked_sub(dts_ticks).ok_or_else(|| invalid_arg("PTS/DTS overflow"))?;
        if cto < i64::from(i32::MIN) || cto > i64::from(i32::MAX) {
            return Err(invalid_arg("composition time offset exceeds i32 range"));
        }
        let q = QueuedSample {
            pts: sample.pts, duration: sample.duration, duration_ticks,
            cto_ticks: (cto != 0).then_some(cto), keyframe: sample.keyframe, payload: sample.payload,
        };
        match sample.track_kind {
            WebTrackKind::Video => self.pending_video.push(q),
            WebTrackKind::Audio => self.pending_audio.push(q),
        }
        Ok(())
    }

    /// Flushes queued samples into a valid `moof` + `mdat` segment and records an OPFS checkpoint.
    pub fn flush_media_segment(&mut self) -> ContainerResult<FlushedMediaSegment> {
        if self.pending_video.is_empty() && self.pending_audio.is_empty() {
            return Err(invalid_arg("cannot flush empty media segment"));
        }
        let mut samples = Vec::with_capacity(self.pending_video.len() + self.pending_audio.len());
        let mut mdat = Vec::new();
        let mut start_pts: Option<RationalTime> = None;
        let v_dur = drain_track(&self.pending_video, TrackKind::Video, &self.video_entry,
            self.video_timescale, &mut mdat, &mut start_pts, &mut samples)?;
        let a_dur = match (self.audio_timescale, &self.audio_entry) {
            (Some(ts), Some(entry)) => drain_track(&self.pending_audio, TrackKind::Audio, entry,
                ts, &mut mdat, &mut start_pts, &mut samples)?,
            _ => RationalTime::ZERO,
        };
        let mut bytes = self.muxer.create_media_segment_metadata(&samples)
            .map_err(|err| ContainerError::Mp4Codec(err.to_string()))?;
        bytes.extend_from_slice(&mdat);
        let sample_count = samples.len();
        let duration = if v_dur.is_positive() { v_dur } else { a_dur };
        let start_pts = start_pts.unwrap_or(RationalTime::ZERO);
        let sha256_hex = sha256_hex_digest(&bytes);
        let sequence_number = self.next_sequence_number;
        self.next_sequence_number = self.next_sequence_number.saturating_add(1);
        let byte_offset = self.manifest.total_media_bytes;
        let byte_length = bytes.len() as u64;
        self.manifest.total_media_bytes = self.manifest.total_media_bytes.saturating_add(byte_length);
        self.manifest.segments.push(OpfsSegmentCheckpoint {
            sequence_number, byte_offset, byte_length, sha256_hex: sha256_hex.clone(),
            sample_count, start_pts, duration,
        });
        self.pending_video.clear();
        self.pending_audio.clear();
        Ok(FlushedMediaSegment { sequence_number, bytes, sha256_hex, sample_count, start_pts, duration })
    }

    /// Generates the fMP4 initialization segment (`ftyp` + `moov`) for all observed tracks.
    pub fn init_segment_bytes(&self) -> ContainerResult<Vec<u8>> {
        self.muxer.init_segment_bytes().map_err(|err| ContainerError::Mp4Codec(err.to_string()))
    }
    /// Returns the active stream configuration.
    #[must_use] pub fn config(&self) -> &WebFmp4StreamConfig { &self.config }
    /// Returns the current OPFS checkpoint manifest.
    #[must_use] pub fn checkpoint_manifest(&self) -> &OpfsCheckpointManifest { &self.manifest }
    /// Serializes the OPFS checkpoint manifest to canonical JSON.
    pub fn checkpoint_manifest_json(&self) -> ContainerResult<String> {
        serde_json::to_string_pretty(&self.manifest)
            .map_err(|err| ContainerError::CheckpointCorrupted(err.to_string()))
    }
}

/// Validates an OPFS single-component filename, rejecting traversal, separators, and control chars.
pub fn validate_opfs_filename(name: &str) -> ContainerResult<()> {
    if name.is_empty() || name.len() > MAX_OPFS_FILENAME_LEN {
        return Err(invalid_arg(format!("OPFS filename length must be 1..={MAX_OPFS_FILENAME_LEN}")));
    }
    if name == "." || name == ".." || name.contains("..") {
        return Err(invalid_arg("OPFS filename must not contain path traversal"));
    }
    if name.contains('/') || name.contains('\\') || name.contains('\0') || name.chars().any(char::is_control) {
        return Err(invalid_arg("OPFS filename must not contain path separators or control chars"));
    }
    Ok(())
}

fn drain_track(
    queued: &[QueuedSample], kind: TrackKind, entry: &SampleEntry, timescale: NonZeroU32,
    mdat: &mut Vec<u8>, start_pts: &mut Option<RationalTime>, out: &mut Vec<Sample>,
) -> ContainerResult<RationalTime> {
    let mut total_dur = RationalTime::ZERO;
    for (idx, q) in queued.iter().enumerate() {
        let offset = mdat.len() as u64;
        mdat.extend_from_slice(&q.payload);
        *start_pts = Some(start_pts.map_or(q.pts, |cur| cur.min(q.pts)));
        total_dur = total_dur.checked_add(q.duration).map_err(|e| invalid_arg(e.to_string()))?;
        out.push(Sample {
            track_kind: kind, sample_entry: (idx == 0).then(|| entry.clone()),
            keyframe: matches!(kind, TrackKind::Audio) || q.keyframe, timescale,
            duration: q.duration_ticks,
            composition_time_offset: matches!(kind, TrackKind::Video).then_some(q.cto_ticks).flatten(),
            data_offset: offset, data_size: q.payload.len(), encryption_info: None,
        });
    }
    Ok(total_dur)
}

fn rational_to_ticks_i64(time: RationalTime, timescale: u32) -> ContainerResult<i64> {
    let scaled = i128::from(time.num()).checked_mul(i128::from(timescale))
        .ok_or_else(|| invalid_arg("rational timestamp scaling overflow"))?;
    let den = i128::from(time.den());
    let rounded = if scaled >= 0 { (scaled + (den / 2)) / den } else { (scaled - (den / 2)) / den };
    i64::try_from(rounded).map_err(|_| invalid_arg("scaled timestamp exceeds i64 range"))
}

fn build_video_sample_entry(spec: &VideoCodecSpec) -> SampleEntry {
    let vis = |width: u16, height: u16| VisualSampleEntryFields {
        data_reference_index: VisualSampleEntryFields::DEFAULT_DATA_REFERENCE_INDEX, width, height,
        horizresolution: VisualSampleEntryFields::DEFAULT_HORIZRESOLUTION,
        vertresolution: VisualSampleEntryFields::DEFAULT_VERTRESOLUTION,
        frame_count: VisualSampleEntryFields::DEFAULT_FRAME_COUNT,
        compressorname: VisualSampleEntryFields::NULL_COMPRESSORNAME, depth: VisualSampleEntryFields::DEFAULT_DEPTH,
    };
    match spec {
        VideoCodecSpec::Av1 { width, height, seq_profile, seq_level_idx_0, config_obus } => SampleEntry::Av01(Av01Box {
            visual: vis(*width, *height),
            av1c_box: Av1cBox {
                seq_profile: Uint::new(*seq_profile), seq_level_idx_0: Uint::new(*seq_level_idx_0),
                seq_tier_0: Uint::new(0), high_bitdepth: Uint::new(0), twelve_bit: Uint::new(0),
                monochrome: Uint::new(0), chroma_subsampling_x: Uint::new(1),
                chroma_subsampling_y: Uint::new(1), chroma_sample_position: Uint::new(0),
                initial_presentation_delay_minus_one: None, config_obus: config_obus.clone(),
            }, unknown_boxes: Vec::new(),
        }),
        VideoCodecSpec::H264 { width, height, avc_profile_indication, profile_compatibility,
            avc_level_indication, sps_list, pps_list } => {
            let ext = !matches!(avc_profile_indication, 66 | 77 | 88);
            SampleEntry::Avc1(Avc1Box {
                visual: vis(*width, *height),
                avcc_box: AvccBox {
                    avc_profile_indication: *avc_profile_indication, profile_compatibility: *profile_compatibility,
                    avc_level_indication: *avc_level_indication, length_size_minus_one: Uint::new(3),
                    sps_list: sps_list.clone(), pps_list: pps_list.clone(),
                    chroma_format: ext.then_some(Uint::new(1)), bit_depth_luma_minus8: ext.then_some(Uint::new(0)),
                    bit_depth_chroma_minus8: ext.then_some(Uint::new(0)), sps_ext_list: Vec::new(),
                }, unknown_boxes: Vec::new(),
            })
        }
    }
}

fn build_audio_sample_entry(spec: &AudioCodecSpec) -> SampleEntry {
    let af = |rate: u32, ch: u16| AudioSampleEntryFields {
        data_reference_index: AudioSampleEntryFields::DEFAULT_DATA_REFERENCE_INDEX,
        channelcount: ch, samplesize: AudioSampleEntryFields::DEFAULT_SAMPLESIZE,
        samplerate: FixedPointNumber::new(u16::try_from(rate).unwrap_or(48_000), 0),
    };
    match spec {
        AudioCodecSpec::Opus { sample_rate, channel_count } => SampleEntry::Opus(OpusBox {
            audio: af(*sample_rate, *channel_count),
            dops_box: DopsBox { output_channel_count: u8::try_from(*channel_count).unwrap_or(2),
                pre_skip: 312, input_sample_rate: *sample_rate, output_gain: 0 }, unknown_boxes: Vec::new(),
        }),
        AudioCodecSpec::AacLc { sample_rate, channel_count, audio_specific_config } => SampleEntry::Mp4a(Mp4aBox {
            audio: af(*sample_rate, *channel_count),
            esds_box: EsdsBox { es: EsDescriptor {
                es_id: EsDescriptor::MIN_ES_ID, stream_priority: EsDescriptor::LOWEST_STREAM_PRIORITY,
                depends_on_es_id: None, url_string: None, ocr_es_id: None,
                dec_config_descr: DecoderConfigDescriptor {
                    object_type_indication: DecoderConfigDescriptor::OBJECT_TYPE_INDICATION_AUDIO_ISO_IEC_14496_3,
                    stream_type: DecoderConfigDescriptor::STREAM_TYPE_AUDIO,
                    up_stream: DecoderConfigDescriptor::UP_STREAM_FALSE, buffer_size_db: Uint::new(0),
                    max_bitrate: 192_000, avg_bitrate: 128_000,
                    dec_specific_info: Some(DecoderSpecificInfo { payload: audio_specific_config.clone() }),
                }, sl_config_descr: SlConfigDescriptor,
            } }, unknown_boxes: Vec::new(),
        }),
    }
}

fn sha256_hex_digest(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(64);
    for byte in Sha256::digest(bytes) { out.push_str(&format!("{byte:02x}")); }
    out
}

fn invalid_arg(message: impl Into<String>) -> ContainerError { ContainerError::InvalidArgument(message.into()) }
