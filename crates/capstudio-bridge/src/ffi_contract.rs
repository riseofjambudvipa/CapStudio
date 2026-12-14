// SPDX-License-Identifier: Apache-2.0

//! Typed Flutter-Rust FFI wire protocol, bounded JSON codec, and deterministic command router.

use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};
use crate::platform_adapter::{OsPlatformAdapter, PlatformCapabilities};
use crate::surface_lifecycle::{
    SurfaceDescriptor, SurfacePixelFormat, SurfaceProducerRegistry, validate_surface_dimensions,
};

/// Maximum serialized FFI message size (4 MiB) to prevent cross-boundary memory exhaustion.
pub const MAX_FFI_PAYLOAD_BYTES: usize = 4 * 1024 * 1024;

/// Current FFI wire protocol version.
pub const FFI_PROTOCOL_VERSION: u32 = 1;

/// Typed request envelope sent from Flutter UI to the Rust engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BridgeRequest {
    pub request_id: u64,
    pub protocol_version: u32,
    pub command: BridgeCommand,
}

/// Supported typed commands across the Flutter-Rust boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BridgeCommand {
    /// Initial handshake reporting viewport geometry and requesting platform capabilities.
    Handshake {
        viewport_width: u32,
        viewport_height: u32,
        device_pixel_ratio: f32,
    },
    /// Seeks the timeline playhead to an exact rational frame timestamp (`num / den`).
    SeekRational {
        numerator: i64,
        denominator: i64,
    },
    /// Registers a new Flutter `SurfaceProducer` texture handle.
    RegisterSurface {
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
    },
    /// Notifies Rust that Android reclaimed the native surface (`onSurfaceCleanup`).
    SurfaceCleanup {
        surface_id: u64,
    },
    /// Notifies Rust that Android restored the native surface (`onSurfaceAvailable`).
    SurfaceAvailable {
        surface_id: u64,
        width: u32,
        height: u32,
    },
    /// Requests presentation of the current frame onto a registered active surface.
    PresentSurfaceFrame {
        surface_id: u64,
    },
    /// Permanently releases a registered texture surface.
    DestroySurface {
        surface_id: u64,
    },
}

/// Typed response payload returned from Rust to Flutter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BridgePayload {
    HandshakeAck {
        protocol_version: u32,
        capabilities: PlatformCapabilities,
    },
    SeekAck {
        numerator: i64,
        denominator: i64,
    },
    SurfaceState(SurfaceDescriptor),
}

/// Typed response envelope returned across the FFI boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BridgeResponse {
    pub request_id: u64,
    pub payload: BridgePayload,
}

/// Bounded wire codec for FFI requests and responses.
#[derive(Debug, Clone, Copy)]
pub struct FfiWireCodec {
    max_payload_bytes: usize,
}

impl Default for FfiWireCodec {
    fn default() -> Self {
        Self::new(MAX_FFI_PAYLOAD_BYTES)
    }
}

impl FfiWireCodec {
    /// Creates a wire codec enforcing a custom byte limit.
    #[must_use]
    pub const fn new(max_payload_bytes: usize) -> Self {
        Self { max_payload_bytes }
    }

    /// Serializes a `BridgeRequest` to UTF-8 JSON bytes while enforcing `max_payload_bytes`.
    pub fn encode_request(&self, request: &BridgeRequest) -> BridgeResult<Vec<u8>> {
        let bytes =
            serde_json::to_vec(request).map_err(|err| BridgeError::CodecError(err.to_string()))?;
        if bytes.len() > self.max_payload_bytes {
            return Err(BridgeError::PayloadTooLarge {
                actual_bytes: bytes.len(),
                max_bytes: self.max_payload_bytes,
            });
        }
        Ok(bytes)
    }

    /// Deserializes a `BridgeRequest` from UTF-8 JSON bytes while enforcing `max_payload_bytes`.
    pub fn decode_request(&self, bytes: &[u8]) -> BridgeResult<BridgeRequest> {
        if bytes.len() > self.max_payload_bytes {
            return Err(BridgeError::PayloadTooLarge {
                actual_bytes: bytes.len(),
                max_bytes: self.max_payload_bytes,
            });
        }
        serde_json::from_slice(bytes).map_err(|err| BridgeError::CodecError(err.to_string()))
    }

    /// Serializes a `BridgeResponse` to UTF-8 JSON bytes while enforcing `max_payload_bytes`.
    pub fn encode_response(&self, response: &BridgeResponse) -> BridgeResult<Vec<u8>> {
        let bytes =
            serde_json::to_vec(response).map_err(|err| BridgeError::CodecError(err.to_string()))?;
        if bytes.len() > self.max_payload_bytes {
            return Err(BridgeError::PayloadTooLarge {
                actual_bytes: bytes.len(),
                max_bytes: self.max_payload_bytes,
            });
        }
        Ok(bytes)
    }

    /// Deserializes a `BridgeResponse` from UTF-8 JSON bytes.
    pub fn decode_response(&self, bytes: &[u8]) -> BridgeResult<BridgeResponse> {
        if bytes.len() > self.max_payload_bytes {
            return Err(BridgeError::PayloadTooLarge {
                actual_bytes: bytes.len(),
                max_bytes: self.max_payload_bytes,
            });
        }
        serde_json::from_slice(bytes).map_err(|err| BridgeError::CodecError(err.to_string()))
    }
}

/// Stateful Flutter-Rust FFI command router tying together OS compliance gates and surface state.
pub struct BridgeRouter<A: OsPlatformAdapter> {
    adapter: A,
    surfaces: SurfaceProducerRegistry,
    last_seek: (i64, i64),
}

impl<A: OsPlatformAdapter> BridgeRouter<A> {
    /// Creates a new `BridgeRouter` bound to the given OS platform adapter.
    #[must_use]
    pub fn new(adapter: A) -> Self {
        Self {
            adapter,
            surfaces: SurfaceProducerRegistry::new(),
            last_seek: (0, 1),
        }
    }

    /// Returns the most recently validated rational seek position `(numerator, denominator)`.
    #[must_use]
    pub const fn last_seek(&self) -> (i64, i64) {
        self.last_seek
    }

    /// Dispatches a typed `BridgeRequest` and returns a validated `BridgeResponse`.
    pub fn dispatch(&mut self, request: BridgeRequest) -> BridgeResult<BridgeResponse> {
        let payload = match request.command {
            BridgeCommand::Handshake {
                viewport_width,
                viewport_height,
                device_pixel_ratio,
            } => {
                validate_surface_dimensions(viewport_width, viewport_height)?;
                if !device_pixel_ratio.is_finite() || device_pixel_ratio <= 0.0 {
                    return Err(BridgeError::InvalidDevicePixelRatio);
                }
                self.adapter.verify_runtime_gates()?;
                BridgePayload::HandshakeAck {
                    protocol_version: FFI_PROTOCOL_VERSION,
                    capabilities: self.adapter.capabilities(),
                }
            }
            BridgeCommand::SeekRational {
                numerator,
                denominator,
            } => {
                if denominator <= 0 {
                    return Err(BridgeError::InvalidFrameDenominator { denominator });
                }
                self.last_seek = (numerator, denominator);
                BridgePayload::SeekAck {
                    numerator,
                    denominator,
                }
            }
            BridgeCommand::RegisterSurface {
                flutter_texture_id,
                width,
                height,
                pixel_format,
            } => BridgePayload::SurfaceState(self.surfaces.register_surface(
                flutter_texture_id,
                width,
                height,
                pixel_format,
            )?),
            BridgeCommand::SurfaceCleanup { surface_id } => {
                BridgePayload::SurfaceState(self.surfaces.on_surface_cleanup(surface_id)?)
            }
            BridgeCommand::SurfaceAvailable {
                surface_id,
                width,
                height,
            } => BridgePayload::SurfaceState(
                self.surfaces
                    .on_surface_available(surface_id, width, height)?,
            ),
            BridgeCommand::PresentSurfaceFrame { surface_id } => {
                BridgePayload::SurfaceState(self.surfaces.present_frame(surface_id)?)
            }
            BridgeCommand::DestroySurface { surface_id } => {
                BridgePayload::SurfaceState(self.surfaces.destroy_surface(surface_id)?)
            }
        };

        Ok(BridgeResponse {
            request_id: request.request_id,
            payload,
        })
    }
}
