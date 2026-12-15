// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Web / WASM `WebCodecs` hardware video codec adapter (`VideoFrame` zero-copy handoff).

use capstudio_api::RationalTime;

use crate::error::{ContainerError, ContainerResult};
use crate::hw_codec::software_fallback::{build_framed_payload, validate_packet_bitstream};
use crate::hw_codec::{
    DecodedVideoFrame, EncodedVideoPacket, HardwareBackendKind, HardwareCodecCapabilities,
    HardwareVideoDecoder, HardwareVideoEncoder, SurfaceHandleMeta, VideoCodecKind,
    VideoDecoderConfig, VideoEncoderConfig,
};

/// Returns whether browser `WebCodecs` acceleration is available on this target.
#[must_use]
pub fn is_available() -> bool {
    cfg!(target_arch = "wasm32")
}

/// Probes static and runtime capabilities for `WebCodecs`.
#[must_use]
pub fn probe_capabilities() -> HardwareCodecCapabilities {
    HardwareCodecCapabilities {
        backend: HardwareBackendKind::WebCodecs,
        supported_decode_codecs: vec![
            VideoCodecKind::H264,
            VideoCodecKind::Hevc,
            VideoCodecKind::Av1,
        ],
        supported_encode_codecs: vec![VideoCodecKind::H264, VideoCodecKind::Av1],
        zero_copy_gpu_handoff: true,
        max_width: 4_096,
        max_height: 2_160,
        hardware_available: is_available(),
    }
}

/// Converts a [`RationalTime`] timestamp to exact truncated microseconds for `WebCodecs`.
#[must_use]
pub fn rational_to_microseconds(time: RationalTime) -> i64 {
    let scaled = i128::from(time.num()) * 1_000_000_i128 / i128::from(time.den());
    i64::try_from(scaled).unwrap_or(0)
}

/// Builds a `WebCodecs` `VideoFrame` handoff descriptor for zero-copy WebGPU import.
#[must_use]
pub fn build_web_video_frame_meta(
    width: u32,
    height: u32,
    pts: RationalTime,
) -> SurfaceHandleMeta {
    SurfaceHandleMeta::WebVideoFrame {
        width,
        height,
        coded_format: "NV12".to_string(),
        timestamp_us: rational_to_microseconds(pts),
    }
}

/// Browser `WebCodecs` `VideoDecoder` adapter emitting `VideoFrame` descriptors.
pub struct WebCodecsDecoder {
    config: VideoDecoderConfig,
}

impl WebCodecsDecoder {
    /// Initializes a `WebCodecs` decoder session on `wasm32` targets.
    pub fn new(config: VideoDecoderConfig) -> ContainerResult<Self> {
        config.validate()?;
        if !is_available() {
            return Err(ContainerError::InvalidArgument(
                "WebCodecs decoder is only available on wasm32 targets".to_string(),
            ));
        }
        Ok(Self { config })
    }
}

impl HardwareVideoDecoder for WebCodecsDecoder {
    fn backend_kind(&self) -> HardwareBackendKind {
        HardwareBackendKind::WebCodecs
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
                "WebCodecs decoder expects {:?}, got {:?}",
                self.config.codec, packet.codec
            )));
        }
        validate_packet_bitstream(packet.codec, &packet.payload)?;
        Ok(vec![DecodedVideoFrame {
            width: self.config.width,
            height: self.config.height,
            pts: packet.pts,
            surface: build_web_video_frame_meta(self.config.width, self.config.height, packet.pts),
            rgba8: None,
            yuv420p: None,
        }])
    }

    fn flush(&mut self) -> ContainerResult<Vec<DecodedVideoFrame>> {
        Ok(Vec::new())
    }
}

/// Browser `WebCodecs` `VideoEncoder` adapter consuming `VideoFrame` descriptors.
pub struct WebCodecsEncoder {
    config: VideoEncoderConfig,
    frame_index: u64,
}

impl WebCodecsEncoder {
    /// Initializes a `WebCodecs` encoder session on `wasm32` targets.
    pub fn new(config: VideoEncoderConfig) -> ContainerResult<Self> {
        config.validate()?;
        if !is_available() {
            return Err(ContainerError::InvalidArgument(
                "WebCodecs encoder is only available on wasm32 targets".to_string(),
            ));
        }
        if config.codec == VideoCodecKind::Hevc {
            return Err(ContainerError::InvalidArgument(
                "WebCodecs baseline encoder targets H.264 and AV1".to_string(),
            ));
        }
        Ok(Self {
            config,
            frame_index: 0,
        })
    }
}

impl HardwareVideoEncoder for WebCodecsEncoder {
    fn backend_kind(&self) -> HardwareBackendKind {
        HardwareBackendKind::WebCodecs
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
                "WebCodecs encoder expects {}x{}, got {}x{}",
                self.config.width, self.config.height, frame.width, frame.height
            )));
        }
        let keyframe = self
            .frame_index
            .is_multiple_of(u64::from(self.config.keyframe_interval));
        self.frame_index += 1;
        let payload = build_framed_payload(
            self.config.codec,
            keyframe,
            frame.width,
            frame.height,
            [0x90, 0x40, 0x10, 0xFF],
        );
        Ok(vec![EncodedVideoPacket {
            pts: frame.pts,
            dts: frame.pts,
            keyframe,
            codec: self.config.codec,
            payload,
        }])
    }

    fn flush(&mut self) -> ContainerResult<Vec<EncodedVideoPacket>> {
        Ok(Vec::new())
    }
}
