// SPDX-License-Identifier: Apache-2.0

//! OS-agnostic zero-copy [`ExternalTextureTarget`] contract and deterministic 3-slot
//! [`TripleBufferSwapRing`] with generation fencing for Flutter `SurfaceProducer` /
//! `TextureRegistry` presentation across Linux, macOS/iOS, Windows, Android, Web, and headless CI.

use crate::error::{RenderError, RenderResult};
pub use crate::external_texture_types::{
    HeadlessRgbaTextureTarget, NativeTextureHandle, SurfacePixelFormat, TextureSlot,
    TextureSlotState,
};

/// Fixed slot count for the deterministic triple-buffer swap ring.
pub const SWAP_RING_SLOTS: usize = 3;
/// Maximum supported external texture width (8K UHD safety ceiling).
pub const MAX_EXTERNAL_TEXTURE_WIDTH: u32 = 7_680;
/// Maximum supported external texture height (8K UHD safety ceiling).
pub const MAX_EXTERNAL_TEXTURE_HEIGHT: u32 = 4_320;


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


