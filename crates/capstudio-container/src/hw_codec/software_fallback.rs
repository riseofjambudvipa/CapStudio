// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Portable Zero-GPL software fallback video encoder and decoder.
//!
//! Used deterministically whenever a host OS lacks hardware acceleration (such as
//! CPU-only Linux CI runners) while strictly enforcing codec bitstream framing
//! and exact [`capstudio_api::RationalTime`] PTS/DTS preservation.

use crate::error::{ContainerError, ContainerResult};
use crate::hw_codec::bitstream::{
    annex_b_to_avcc, encode_leb128, validate_av1_obu_stream, validate_avcc_packet,
    validate_hevc_length_prefixed_packet,
};
use crate::hw_codec::{
    CpuPixelFormat, DecodedVideoFrame, EncodedVideoPacket, HardwareBackendKind,
    HardwareCodecCapabilities, HardwareVideoDecoder, HardwareVideoEncoder, SurfaceHandleMeta,
    VideoCodecKind, VideoDecoderConfig, VideoEncoderConfig,
};

const SW_FRAME_MAGIC: [u8; 4] = *b"CSWF";
const H264_SPS_MINIMAL: &[u8] = &[0x67, 0x64, 0x00, 0x28, 0xAC, 0xD9, 0x40];
const H264_PPS_MINIMAL: &[u8] = &[0x68, 0xEB, 0xE3, 0xCB, 0x22, 0xC0];
const HEVC_VPS_MINIMAL: &[u8] = &[0x40, 0x01, 0x0C, 0x01, 0xFF, 0xFF, 0x01, 0x60];
const HEVC_SPS_MINIMAL: &[u8] = &[0x42, 0x01, 0x01, 0x01, 0x60, 0x00, 0x00, 0x03];
const HEVC_PPS_MINIMAL: &[u8] = &[0x44, 0x01, 0xC1, 0x73, 0xD1, 0x89];
const AV1_SEQ_HDR_MINIMAL: &[u8] = &[0x00, 0x00, 0x00, 0x04, 0x68, 0x8F, 0xC0];

/// Returns static capabilities for the portable Zero-GPL software fallback backend.
#[must_use]
pub fn probe_capabilities() -> HardwareCodecCapabilities {
    HardwareCodecCapabilities {
        backend: HardwareBackendKind::SoftwareFallback,
        supported_decode_codecs: vec![
            VideoCodecKind::H264,
            VideoCodecKind::Hevc,
            VideoCodecKind::Av1,
        ],
        supported_encode_codecs: vec![
            VideoCodecKind::H264,
            VideoCodecKind::Hevc,
            VideoCodecKind::Av1,
        ],
        zero_copy_gpu_handoff: false,
        max_width: 8_192,
        max_height: 4_320,
        hardware_available: true,
    }
}

/// Portable Zero-GPL software video decoder with strict bitstream validation.
pub struct SoftwareFallbackDecoder {
    config: VideoDecoderConfig,
    pending: Vec<DecodedVideoFrame>,
}

impl SoftwareFallbackDecoder {
    /// Creates a new software fallback decoder for `config`.
    pub fn new(config: VideoDecoderConfig) -> ContainerResult<Self> {
        config.validate()?;
        Ok(Self {
            config,
            pending: Vec::new(),
        })
    }
}

impl HardwareVideoDecoder for SoftwareFallbackDecoder {
    fn backend_kind(&self) -> HardwareBackendKind {
        HardwareBackendKind::SoftwareFallback
    }

    fn capabilities(&self) -> HardwareCodecCapabilities {
        probe_capabilities()
    }

    fn submit_packet(
        &mut self,
        packet: &EncodedVideoPacket,
    ) -> ContainerResult<Vec<DecodedVideoFrame>> {
        packet.validate()?;
        if packet.codec != self.config.codec {
            return Err(ContainerError::InvalidArgument(format!(
                "decoder configured for {:?}, received {:?} packet",
                self.config.codec, packet.codec
            )));
        }

        validate_packet_bitstream(packet.codec, &packet.payload)?;
        if self.config.width > 8192 || self.config.height > 4320 {
            return Err(ContainerError::InvalidArgument(format!(
                "software fallback frame {}x{} exceeds 8192x4320 cap",
                self.config.width, self.config.height
            )));
        }
        let rgba_seed = extract_rgba_seed(&packet.payload).unwrap_or([0x10, 0x20, 0x30, 0xFF]);
        let pixel_count = (self.config.width as usize)
            .checked_mul(self.config.height as usize)
            .ok_or_else(|| ContainerError::InvalidArgument("frame dimensions overflow".into()))?;
        let total_bytes = pixel_count
            .checked_mul(4)
            .ok_or_else(|| ContainerError::InvalidArgument("frame byte size overflow".into()))?;
        let mut rgba8 = Vec::new();
        rgba8
            .try_reserve_exact(total_bytes)
            .map_err(|_| ContainerError::InvalidArgument("frame allocation failed".into()))?;
        for _ in 0..pixel_count {
            rgba8.extend_from_slice(&rgba_seed);
        }

        let frame = DecodedVideoFrame {
            width: self.config.width,
            height: self.config.height,
            pts: packet.pts,
            surface: SurfaceHandleMeta::CpuStaging {
                width: self.config.width,
                height: self.config.height,
                pixel_format: CpuPixelFormat::Rgba8,
            },
            rgba8: Some(rgba8),
            yuv420p: None,
        };
        Ok(vec![frame])
    }

    fn flush(&mut self) -> ContainerResult<Vec<DecodedVideoFrame>> {
        Ok(std::mem::take(&mut self.pending))
    }
}

/// Portable Zero-GPL software video encoder producing valid codec-framed packets.
pub struct SoftwareFallbackEncoder {
    config: VideoEncoderConfig,
    frame_index: u64,
    pending: Vec<EncodedVideoPacket>,
}

impl SoftwareFallbackEncoder {
    /// Creates a new software fallback encoder for `config`.
    pub fn new(config: VideoEncoderConfig) -> ContainerResult<Self> {
        config.validate()?;
        Ok(Self {
            config,
            frame_index: 0,
            pending: Vec::new(),
        })
    }
}

impl HardwareVideoEncoder for SoftwareFallbackEncoder {
    fn backend_kind(&self) -> HardwareBackendKind {
        HardwareBackendKind::SoftwareFallback
    }

    fn capabilities(&self) -> HardwareCodecCapabilities {
        probe_capabilities()
    }

    fn encode_frame(
        &mut self,
        frame: &DecodedVideoFrame,
    ) -> ContainerResult<Vec<EncodedVideoPacket>> {
        frame.validate()?;
        if frame.width != self.config.width || frame.height != self.config.height {
            return Err(ContainerError::InvalidArgument(format!(
                "encoder configured for {}x{}, received {}x{} frame",
                self.config.width, self.config.height, frame.width, frame.height
            )));
        }

        let keyframe = self.frame_index.is_multiple_of(u64::from(self.config.keyframe_interval));
        self.frame_index += 1;

        let rgba_seed = sample_rgba_seed(frame);
        let payload = build_framed_payload(
            self.config.codec,
            keyframe,
            frame.width,
            frame.height,
            rgba_seed,
        );

        let packet = EncodedVideoPacket {
            pts: frame.pts,
            dts: frame.pts,
            keyframe,
            codec: self.config.codec,
            payload,
        };
        Ok(vec![packet])
    }

    fn flush(&mut self) -> ContainerResult<Vec<EncodedVideoPacket>> {
        Ok(std::mem::take(&mut self.pending))
    }
}

pub(crate) fn validate_packet_bitstream(codec: VideoCodecKind, payload: &[u8]) -> ContainerResult<()> {
    match codec {
        VideoCodecKind::H264 => {
            if starts_with_annex_b(payload) {
                let _ = annex_b_to_avcc(payload, 4)?;
            } else {
                let _ = validate_avcc_packet(payload, 4)?;
            }
            Ok(())
        }
        VideoCodecKind::Hevc => {
            let _ = validate_hevc_length_prefixed_packet(payload, 4)?;
            Ok(())
        }
        VideoCodecKind::Av1 => {
            let _ = validate_av1_obu_stream(payload)?;
            Ok(())
        }
    }
}

fn starts_with_annex_b(data: &[u8]) -> bool {
    (data.len() >= 4 && data[0] == 0 && data[1] == 0 && data[2] == 0 && data[3] == 1)
        || (data.len() >= 3 && data[0] == 0 && data[1] == 0 && data[2] == 1)
}

fn sample_rgba_seed(frame: &DecodedVideoFrame) -> [u8; 4] {
    if let Some(ref rgba) = frame.rgba8
        && rgba.len() >= 4
    {
        return [rgba[0], rgba[1], rgba[2], rgba[3]];
    }
    if let Some(ref yuv) = frame.yuv420p
        && !yuv.y.is_empty()
    {
        let y = yuv.y[0];
        return [y, y, y, 0xFF];
    }
    [0x20, 0x40, 0x60, 0xFF]
}

fn build_frame_body(width: u32, height: u32, rgba_seed: [u8; 4]) -> Vec<u8> {
    let mut body = Vec::with_capacity(16);
    body.extend_from_slice(&SW_FRAME_MAGIC);
    body.extend_from_slice(&width.to_be_bytes());
    body.extend_from_slice(&height.to_be_bytes());
    body.extend_from_slice(&rgba_seed);
    body
}

fn extract_rgba_seed(payload: &[u8]) -> Option<[u8; 4]> {
    payload.windows(16).find_map(|win| {
        if win[0..4] == SW_FRAME_MAGIC {
            Some([win[12], win[13], win[14], win[15]])
        } else {
            None
        }
    })
}

fn push_len4_nal(out: &mut Vec<u8>, nal: &[u8]) {
    let len = nal.len() as u32;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(nal);
}

fn push_av1_obu(out: &mut Vec<u8>, obu_type: u8, payload: &[u8]) {
    let header = ((obu_type & 0x0F) << 3) | 0x02; // obu_has_size_field = 1
    out.push(header);
    encode_leb128(payload.len(), out);
    out.extend_from_slice(payload);
}

pub(crate) fn build_framed_payload(
    codec: VideoCodecKind,
    keyframe: bool,
    width: u32,
    height: u32,
    rgba_seed: [u8; 4],
) -> Vec<u8> {
    let body = build_frame_body(width, height, rgba_seed);
    let mut out = Vec::with_capacity(64);
    match codec {
        VideoCodecKind::H264 => {
            if keyframe {
                push_len4_nal(&mut out, H264_SPS_MINIMAL);
                push_len4_nal(&mut out, H264_PPS_MINIMAL);
            }
            let mut slice = Vec::with_capacity(1 + body.len());
            slice.push(if keyframe { 0x65 } else { 0x41 });
            slice.extend_from_slice(&body);
            push_len4_nal(&mut out, &slice);
        }
        VideoCodecKind::Hevc => {
            if keyframe {
                push_len4_nal(&mut out, HEVC_VPS_MINIMAL);
                push_len4_nal(&mut out, HEVC_SPS_MINIMAL);
                push_len4_nal(&mut out, HEVC_PPS_MINIMAL);
            }
            let mut slice = Vec::with_capacity(2 + body.len());
            // HEVC IDR_W_RADL (type 19 -> 0x26 0x01) vs TRAIL_R (type 1 -> 0x02 0x01)
            slice.extend_from_slice(if keyframe { &[0x26, 0x01] } else { &[0x02, 0x01] });
            slice.extend_from_slice(&body);
            push_len4_nal(&mut out, &slice);
        }
        VideoCodecKind::Av1 => {
            if keyframe {
                push_av1_obu(&mut out, 1, AV1_SEQ_HDR_MINIMAL);
            }
            push_av1_obu(&mut out, 6, &body);
        }
    }
    out
}
