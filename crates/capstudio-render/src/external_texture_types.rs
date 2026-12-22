// SPDX-License-Identifier: Apache-2.0

//! Core external texture descriptor types, native GPU handle variants, swap-ring slot
//! state, and the CPU-only [`HeadlessRgbaTextureTarget`] parity adapter.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};
use crate::external_texture::{ExternalTextureTarget, SWAP_RING_SLOTS, TripleBufferSwapRing};
use crate::oracle::{ParityReport, Rgba8Frame, verify_preview_export_parity};

/// Pixel format negotiated for zero-copy external texture presentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SurfacePixelFormat {
    /// 8-bit unsigned normalized RGBA (`4` bytes/pixel).
    Rgba8Unorm,
    /// 8-bit unsigned normalized BGRA (`4` bytes/pixel).
    Bgra8Unorm,
}

impl SurfacePixelFormat {
    /// Returns the number of bytes per pixel for this surface format.
    #[must_use]
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgba8Unorm | Self::Bgra8Unorm => 4,
        }
    }
}

/// Platform-native GPU texture handle or headless RGBA fallback descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NativeTextureHandle {
    /// Linux Wayland/GBM DMA-BUF file descriptor with DRM modifier.
    DmaBufFd {
        /// Exported DMA-BUF file descriptor.
        fd: i32,
        /// DRM format modifier.
        modifier: u64,
        /// Row stride in bytes.
        stride: u32,
    },
    /// macOS / iOS `IOSurfaceRef` native handle.
    IoSurface {
        /// Opaque `IOSurfaceRef` pointer value.
        ptr: u64,
        /// Plane index (`0` for packed RGBA/BGRA).
        plane: u32,
        /// Row stride in bytes.
        stride: u32,
    },
    /// Windows DXGI shared NT handle guarded by a keyed mutex.
    DxgiNtHandle {
        /// Shared `HANDLE` value.
        handle: u64,
        /// `IDXGIKeyedMutex` synchronization key.
        keyed_mutex_key: u64,
        /// Row stride in bytes.
        stride: u32,
    },
    /// Android `AHardwareBuffer` native pointer (`SurfaceProducer`).
    AHardwareBuffer {
        /// Opaque `AHardwareBuffer*` pointer value.
        ptr: u64,
        /// Row stride in bytes.
        stride: u32,
    },
    /// WebGPU / OffscreenCanvas texture target identifier.
    WebCanvas {
        /// Registered browser canvas identifier.
        canvas_id: u64,
    },
    /// CPU-only headless RGBA8 staging fallback for CI and software verification.
    HeadlessRgba {
        /// Frame width in pixels.
        width: u32,
        /// Frame height in pixels.
        height: u32,
    },
}

impl NativeTextureHandle {
    /// Returns `true` for zero-copy OS GPU handles, or `false` for headless CPU RGBA.
    #[must_use]
    pub const fn is_zero_copy(&self) -> bool {
        !matches!(self, Self::HeadlessRgba { .. })
    }

    /// Re-dimensions a `HeadlessRgba` handle while preserving native handle metadata.
    #[must_use]
    pub const fn resized_for(self, width: u32, height: u32) -> Self {
        match self {
            Self::HeadlessRgba { .. } => Self::HeadlessRgba { width, height },
            other => other,
        }
    }
}

/// Lifecycle state of an individual slot inside the 3-slot swap ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TextureSlotState {
    /// Slot is checked out by the compositor for writing a new frame.
    Writing,
    /// Slot contains a completed frame ready to be picked up for display scanout.
    Ready,
    /// Slot is currently bound by the display consumer and must not be overwritten.
    InFlightDisplay,
}

/// Single buffer slot inside a [`TripleBufferSwapRing`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextureSlot {
    /// Slot index within the 3-slot ring (`0..3`).
    pub slot_index: usize,
    /// Surface generation epoch under which this slot was bound.
    pub generation: u64,
    /// Monotonically increasing frame sequence number (`0` before first commit).
    pub frame_seq: u64,
    /// Current state of this slot (`Writing`, `Ready`, or `InFlightDisplay`).
    pub state: TextureSlotState,
    /// Underlying native GPU or headless fallback texture handle.
    pub handle: NativeTextureHandle,
    /// Optional CPU RGBA/BGRA staging buffer used by headless fallback and parity verification.
    pub rgba_staging: Option<Vec<u8>>,
}

impl TextureSlot {
    /// Writes packed RGBA/BGRA bytes into this slot's CPU staging buffer.
    pub fn write_rgba_bytes(&mut self, bytes: &[u8]) {
        match &mut self.rgba_staging {
            Some(buf) => {
                buf.resize(bytes.len(), 0);
                buf.copy_from_slice(bytes);
            }
            None => self.rgba_staging = Some(bytes.to_vec()),
        }
    }
}

/// CPU-only headless RGBA8 external texture target implementing [`ExternalTextureTarget`] with
/// built-in parity verification against [`Rgba8Frame`] reference renders.
#[derive(Debug, Clone)]
pub struct HeadlessRgbaTextureTarget {
    ring: TripleBufferSwapRing,
}

impl HeadlessRgbaTextureTarget {
    /// Creates a new headless RGBA texture target with 3 CPU staging slots.
    pub fn new(width: u32, height: u32, pixel_format: SurfacePixelFormat) -> RenderResult<Self> {
        Ok(Self { ring: TripleBufferSwapRing::new_headless(width, height, pixel_format)? })
    }

    /// Returns a read-only reference to the underlying [`TripleBufferSwapRing`].
    #[must_use]
    pub const fn ring(&self) -> &TripleBufferSwapRing { &self.ring }

    /// Invalidates the current surface generation (pause / cleanup).
    pub fn invalidate_generation(&mut self) -> u64 { self.ring.invalidate_generation() }

    /// Resumes the headless target on `generation + 1` with fresh staging buffers.
    pub fn resume_generation(&mut self, width: u32, height: u32) -> RenderResult<u64> {
        let handle = NativeTextureHandle::HeadlessRgba { width, height };
        self.ring.resume_generation(width, height, [handle; SWAP_RING_SLOTS])
    }

    /// Presents a rendered [`Rgba8Frame`] through `Writing -> Ready -> InFlightDisplay`.
    pub fn present_rgba_frame(&mut self, frame: &Rgba8Frame) -> RenderResult<u64> {
        let (width, height) = self.ring.dimensions();
        if frame.width != width || frame.height != height {
            return Err(RenderError::InvalidDimensions {
                width: frame.width,
                height: frame.height,
                reason: format!("expected {width}x{height} frame for headless texture target"),
            });
        }
        let slot = self.ring.acquire_write_slot()?;
        let (slot_index, generation) = (slot.slot_index, slot.generation);
        slot.write_rgba_bytes(&frame.pixels);
        let seq = self.ring.commit_slot(slot_index, generation)?;
        let _ = self.ring.acquire_display_slot()?;
        Ok(seq)
    }

    /// Verifies the displayed slot against `expected` within `max_channel_delta` (`0` or `1` LSB).
    pub fn verify_display_parity(&self, expected: &Rgba8Frame, max_channel_delta: u8) -> RenderResult<ParityReport> {
        let slot = self.ring.current_display_slot().ok_or_else(|| {
            RenderError::InvalidArgument("no frame is currently in-flight for display".to_string())
        })?;
        let pixels = slot.rgba_staging.as_ref().ok_or_else(|| {
            RenderError::InvalidArgument("display slot has no RGBA staging buffer".to_string())
        })?;
        let (width, height) = self.ring.dimensions();
        let actual = Rgba8Frame { width, height, pixels: pixels.clone() };
        verify_preview_export_parity(expected, &actual, max_channel_delta)
    }
}

impl ExternalTextureTarget for HeadlessRgbaTextureTarget {
    fn acquire_write_slot(&mut self) -> RenderResult<&mut TextureSlot> { self.ring.acquire_write_slot() }
    fn commit_slot(&mut self, slot_index: usize, generation: u64) -> RenderResult<u64> {
        self.ring.commit_slot(slot_index, generation)
    }
    fn acquire_display_slot(&mut self) -> RenderResult<Option<&TextureSlot>> { self.ring.acquire_display_slot() }
    fn pixel_format(&self) -> SurfacePixelFormat { self.ring.pixel_format() }
    fn dimensions(&self) -> (u32, u32) { self.ring.dimensions() }
    fn is_zero_copy(&self) -> bool { self.ring.is_zero_copy() }
}
