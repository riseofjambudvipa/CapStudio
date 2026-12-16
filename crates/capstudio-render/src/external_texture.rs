// SPDX-License-Identifier: Apache-2.0

//! OS-agnostic zero-copy [`ExternalTextureTarget`] contract and deterministic 3-slot
//! [`TripleBufferSwapRing`] with generation fencing for Flutter `SurfaceProducer` /
//! `TextureRegistry` presentation across Linux, macOS/iOS, Windows, Android, Web, and headless CI.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};
use crate::oracle::{ParityReport, Rgba8Frame, verify_preview_export_parity};

/// Fixed slot count for the deterministic triple-buffer swap ring.
pub const SWAP_RING_SLOTS: usize = 3;
/// Maximum supported external texture width (8K UHD safety ceiling).
pub const MAX_EXTERNAL_TEXTURE_WIDTH: u32 = 7_680;
/// Maximum supported external texture height (8K UHD safety ceiling).
pub const MAX_EXTERNAL_TEXTURE_HEIGHT: u32 = 4_320;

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

/// OS-agnostic external texture presentation target backed by a swap ring.
pub trait ExternalTextureTarget {
    /// Acquires a free slot in [`TextureSlotState::Writing`] state for the active generation.
    fn acquire_write_slot(&mut self) -> RenderResult<&mut TextureSlot>;
    /// Commits a checked-out write slot to [`TextureSlotState::Ready`] with generation fencing.
    fn commit_slot(&mut self, slot_index: usize, generation: u64) -> RenderResult<u64>;
    /// Promotes the latest [`TextureSlotState::Ready`] slot to [`TextureSlotState::InFlightDisplay`].
    fn acquire_display_slot(&mut self) -> RenderResult<Option<&TextureSlot>>;
    /// Returns the pixel format configured for this target.
    fn pixel_format(&self) -> SurfacePixelFormat;
    /// Returns the active `(width, height)` dimensions in pixels.
    fn dimensions(&self) -> (u32, u32);
    /// Returns `true` if all slots use zero-copy native OS GPU handles.
    fn is_zero_copy(&self) -> bool;
}

fn validate_dimensions(width: u32, height: u32) -> RenderResult<usize> {
    if width == 0
        || height == 0
        || width > MAX_EXTERNAL_TEXTURE_WIDTH
        || height > MAX_EXTERNAL_TEXTURE_HEIGHT
    {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: format!("must be within 1..={MAX_EXTERNAL_TEXTURE_WIDTH}x1..={MAX_EXTERNAL_TEXTURE_HEIGHT}"),
        });
    }
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| RenderError::InvalidDimensions {
            width,
            height,
            reason: "pixel buffer byte size overflow".to_string(),
        })
}

fn build_slot(slot_index: usize, generation: u64, handle: NativeTextureHandle, bytes: usize) -> TextureSlot {
    let rgba_staging = matches!(handle, NativeTextureHandle::HeadlessRgba { .. }).then(|| vec![0_u8; bytes]);
    TextureSlot { slot_index, generation, frame_seq: 0, state: TextureSlotState::Ready, handle, rgba_staging }
}

/// Deterministic 3-slot triple-buffer swap ring with strict generation fencing.
#[derive(Debug, Clone)]
pub struct TripleBufferSwapRing {
    width: u32,
    height: u32,
    pixel_format: SurfacePixelFormat,
    generation: u64,
    active: bool,
    last_committed_seq: u64,
    slots: [TextureSlot; SWAP_RING_SLOTS],
    write_slot: Option<usize>,
    ready_slot: Option<usize>,
    display_slot: Option<usize>,
    next_cursor: usize,
}

impl TripleBufferSwapRing {
    /// Creates an active 3-slot swap ring bound to explicit `handles` at `generation = 1`.
    pub fn new(
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> RenderResult<Self> {
        let bytes = validate_dimensions(width, height)?;
        let slots = [
            build_slot(0, 1, handles[0], bytes),
            build_slot(1, 1, handles[1], bytes),
            build_slot(2, 1, handles[2], bytes),
        ];
        Ok(Self {
            width,
            height,
            pixel_format,
            generation: 1,
            active: true,
            last_committed_seq: 0,
            slots,
            write_slot: None,
            ready_slot: None,
            display_slot: None,
            next_cursor: 0,
        })
    }

    /// Creates an active 3-slot swap ring backed by CPU [`NativeTextureHandle::HeadlessRgba`].
    pub fn new_headless(width: u32, height: u32, pixel_format: SurfacePixelFormat) -> RenderResult<Self> {
        let handle = NativeTextureHandle::HeadlessRgba { width, height };
        Self::new(width, height, pixel_format, [handle; SWAP_RING_SLOTS])
    }

    /// Returns the current surface generation epoch.
    #[must_use]
    pub const fn generation(&self) -> u64 { self.generation }

    /// Returns `true` if the ring is active and accepting frame writes.
    #[must_use]
    pub const fn is_active(&self) -> bool { self.active }

    /// Returns the last monotonically committed frame sequence number.
    #[must_use]
    pub const fn last_committed_seq(&self) -> u64 { self.last_committed_seq }

    /// Returns a read-only view of all 3 slots in the ring.
    #[must_use]
    pub const fn slots(&self) -> &[TextureSlot; SWAP_RING_SLOTS] { &self.slots }

    /// Returns the currently displayed slot without advancing state, if any.
    #[must_use]
    pub fn current_display_slot(&self) -> Option<&TextureSlot> {
        self.display_slot.map(|idx| &self.slots[idx])
    }

    /// Invalidates the current generation (Android `onSurfaceCleanup` / iOS pause), blocking all
    /// further acquisitions and commits until [`Self::resume_generation`] is called.
    pub fn invalidate_generation(&mut self) -> u64 {
        self.active = false;
        self.write_slot = None;
        self.ready_slot = None;
        self.display_slot = None;
        for slot in &mut self.slots {
            if let Some(buf) = &mut slot.rgba_staging {
                buf.clear();
            }
        }
        self.generation
    }

    /// Resumes the swap ring on `generation + 1` with fresh handles (`onSurfaceAvailable`).
    pub fn resume_generation(
        &mut self,
        width: u32,
        height: u32,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> RenderResult<u64> {
        let bytes = validate_dimensions(width, height)?;
        self.generation += 1;
        let generation = self.generation;
        self.width = width;
        self.height = height;
        self.active = true;
        self.write_slot = None;
        self.ready_slot = None;
        self.display_slot = None;
        self.next_cursor = 0;
        for (idx, handle) in handles.into_iter().enumerate() {
            self.slots[idx] = build_slot(idx, generation, handle, bytes);
        }
        Ok(generation)
    }

    /// Resizes an active swap ring without bumping generation, clearing stale frame buffers.
    pub fn resize_active(&mut self, width: u32, height: u32) -> RenderResult<()> {
        if !self.active {
            return Err(RenderError::InvalidArgument(
                "cannot resize invalidated swap ring; call resume_generation first".to_string(),
            ));
        }
        let bytes = validate_dimensions(width, height)?;
        let generation = self.generation;
        self.width = width;
        self.height = height;
        self.write_slot = None;
        self.ready_slot = None;
        self.display_slot = None;
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            let handle = slot.handle.resized_for(width, height);
            *slot = build_slot(idx, generation, handle, bytes);
        }
        Ok(())
    }

    fn expected_buffer_bytes(&self) -> RenderResult<usize> {
        (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|px| px.checked_mul(self.pixel_format.bytes_per_pixel()))
            .ok_or_else(|| RenderError::InvalidDimensions {
                width: self.width,
                height: self.height,
                reason: "pixel buffer byte size overflow".to_string(),
            })
    }
}

impl ExternalTextureTarget for TripleBufferSwapRing {
    fn acquire_write_slot(&mut self) -> RenderResult<&mut TextureSlot> {
        if !self.active {
            return Err(RenderError::InvalidArgument(format!(
                "swap ring generation {} is invalidated; refusing write acquisition",
                self.generation
            )));
        }
        if let Some(in_use) = self.write_slot {
            return Err(RenderError::InvalidArgument(format!(
                "write slot {in_use} is already checked out; commit it before acquiring another"
            )));
        }
        let idx = (0..SWAP_RING_SLOTS)
            .map(|offset| (self.next_cursor + offset) % SWAP_RING_SLOTS)
            .find(|&c| Some(c) != self.display_slot && Some(c) != self.ready_slot)
            .ok_or_else(|| RenderError::InvalidArgument("no free slot in triple-buffer ring".to_string()))?;
        self.next_cursor = (idx + 1) % SWAP_RING_SLOTS;
        self.write_slot = Some(idx);
        let slot = &mut self.slots[idx];
        slot.generation = self.generation;
        slot.state = TextureSlotState::Writing;
        Ok(slot)
    }

    fn commit_slot(&mut self, slot_index: usize, generation: u64) -> RenderResult<u64> {
        if !self.active {
            return Err(RenderError::InvalidArgument(format!(
                "swap ring generation {} is invalidated; rejecting commit for slot {slot_index}",
                self.generation
            )));
        }
        if generation != self.generation {
            return Err(RenderError::InvalidArgument(format!(
                "stale generation {generation} rejected (active generation is {})",
                self.generation
            )));
        }
        if slot_index >= SWAP_RING_SLOTS || self.write_slot != Some(slot_index) {
            return Err(RenderError::InvalidArgument(format!(
                "slot {slot_index} is not checked out for writing"
            )));
        }
        let expected_bytes = self.expected_buffer_bytes()?;
        let slot = &mut self.slots[slot_index];
        if let Some(buf) = &slot.rgba_staging {
            if buf.len() != expected_bytes {
                return Err(RenderError::InvalidArgument(format!(
                    "staging buffer length {} != expected {} bytes",
                    buf.len(),
                    expected_bytes
                )));
            }
        } else if matches!(slot.handle, NativeTextureHandle::HeadlessRgba { .. }) {
            return Err(RenderError::InvalidArgument("headless RGBA slot missing staging buffer".to_string()));
        }
        self.last_committed_seq += 1;
        let seq = self.last_committed_seq;
        slot.frame_seq = seq;
        slot.generation = self.generation;
        slot.state = TextureSlotState::Ready;
        self.write_slot = None;
        self.ready_slot = Some(slot_index);
        Ok(seq)
    }

    fn acquire_display_slot(&mut self) -> RenderResult<Option<&TextureSlot>> {
        if !self.active {
            return Err(RenderError::InvalidArgument(format!(
                "swap ring generation {} is invalidated; refusing display acquisition",
                self.generation
            )));
        }
        if let Some(ready_idx) = self.ready_slot.take() {
            self.slots[ready_idx].state = TextureSlotState::InFlightDisplay;
            self.display_slot = Some(ready_idx);
            return Ok(Some(&self.slots[ready_idx]));
        }
        Ok(self.display_slot.map(|idx| &self.slots[idx]))
    }

    fn pixel_format(&self) -> SurfacePixelFormat { self.pixel_format }
    fn dimensions(&self) -> (u32, u32) { (self.width, self.height) }
    fn is_zero_copy(&self) -> bool { self.slots.iter().all(|slot| slot.handle.is_zero_copy()) }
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
