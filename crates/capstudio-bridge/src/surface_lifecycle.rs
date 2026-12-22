// SPDX-License-Identifier: Apache-2.0

//! Android `SurfaceProducer` and cross-platform GPU texture surface lifecycle abstraction.
//!
//! Each registered surface owns a deterministic 3-slot [`TripleBufferSwapRing`] with strict
//! generation fencing to guarantee zero use-after-cleanup GPU writes and expose zero-copy
//! RGBA external texture lifecycle hooks over the C-ABI.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, OnceLock};

use capstudio_render::external_texture::{
    ExternalTextureTarget, NativeTextureHandle, SWAP_RING_SLOTS,
    SurfacePixelFormat as RenderSurfacePixelFormat, TripleBufferSwapRing,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{BridgeError, BridgeResult};
use crate::ffi_abi::{error_json, into_c_string};

/// Maximum supported preview/export surface width (8K UHD).
pub const MAX_SURFACE_WIDTH: u32 = 7680;
/// Maximum supported preview/export surface height (8K UHD).
pub const MAX_SURFACE_HEIGHT: u32 = 4320;
/// Maximum permitted raw RGBA buffer length passed across `capstudio_surface_present_rgba` (64 MiB).
pub const MAX_SURFACE_RGBA_BYTES: usize = 64 * 1024 * 1024;

/// Pixel format negotiated between Flutter's texture registry and the Rust `wgpu` compositor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurfacePixelFormat {
    Rgba8UnormSrgb,
    Bgra8UnormSrgb,
    Rgba16Float,
}

impl SurfacePixelFormat {
    /// Decodes a C-ABI numeric pixel format code (`0 = RGBA8`, `1 = BGRA8`, `2 = RGBA16F`).
    #[must_use]
    pub const fn from_ffi_code(code: u32) -> Option<Self> {
        match code {
            0 => Some(Self::Rgba8UnormSrgb),
            1 => Some(Self::Bgra8UnormSrgb),
            2 => Some(Self::Rgba16Float),
            _ => None,
        }
    }

    /// Bytes per pixel for buffer-size validation.
    #[must_use]
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgba8UnormSrgb | Self::Bgra8UnormSrgb => 4,
            Self::Rgba16Float => 8,
        }
    }

    /// Maps this bridge pixel format to `capstudio-render`'s external texture format.
    #[must_use]
    pub const fn to_render_format(self) -> RenderSurfacePixelFormat {
        match self {
            Self::Bgra8UnormSrgb => RenderSurfacePixelFormat::Bgra8Unorm,
            Self::Rgba8UnormSrgb | Self::Rgba16Float => RenderSurfacePixelFormat::Rgba8Unorm,
        }
    }
}

/// Lifecycle state of a registered GPU texture surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurfaceState {
    /// Surface is bound and safe for `wgpu` frame presentation.
    Active,
    /// Native surface was reclaimed by the OS (Android `onSurfaceCleanup`); GPU writes blocked.
    PausedNeedsRecreate,
    /// Surface was permanently destroyed by Flutter; all further operations fail closed.
    Destroyed,
}

impl SurfaceState {
    /// Stable state label for error diagnostics.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::PausedNeedsRecreate => "PausedNeedsRecreate",
            Self::Destroyed => "Destroyed",
        }
    }
}

/// Immutable snapshot describing a registered Flutter texture surface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceDescriptor {
    pub surface_id: u64,
    pub flutter_texture_id: i64,
    pub width: u32,
    pub height: u32,
    pub pixel_format: SurfacePixelFormat,
    pub state: SurfaceState,
    /// Monotonically incremented on every Android `onSurfaceAvailable` re-bind.
    pub generation: u64,
    /// Total frames presented across all active generations.
    pub frames_presented: u64,
}

#[derive(Debug)]
struct SurfaceRingState {
    ring: TripleBufferSwapRing,
    rgba_staging: Vec<u8>,
    last_timestamp_ms: u64,
    has_frame: bool,
}

/// Validates that surface dimensions are strictly positive and within the 8K safety ceiling.
pub fn validate_surface_dimensions(width: u32, height: u32) -> BridgeResult<()> {
    if width == 0 || height == 0 || width > MAX_SURFACE_WIDTH || height > MAX_SURFACE_HEIGHT {
        return Err(BridgeError::InvalidDimensions { width, height });
    }
    Ok(())
}

/// Deterministic registry managing Flutter `SurfaceProducer` lifecycles and triple-buffered
/// external texture swap rings across all platforms.
#[derive(Debug, Default)]
pub struct SurfaceProducerRegistry {
    next_surface_id: u64,
    surfaces: BTreeMap<u64, SurfaceDescriptor>,
    slots: BTreeMap<u64, SurfaceRingState>,
}

impl SurfaceProducerRegistry {
    /// Creates an empty `SurfaceProducerRegistry`.
    #[must_use]
    pub fn new() -> Self {
        Self { next_surface_id: 1, surfaces: BTreeMap::new(), slots: BTreeMap::new() }
    }

    /// Registers a newly created Flutter texture surface (`onSurfaceCreated`).
    pub fn register_surface(
        &mut self,
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
    ) -> BridgeResult<SurfaceDescriptor> {
        let handles = [NativeTextureHandle::HeadlessRgba { width, height }; SWAP_RING_SLOTS];
        self.register_external_surface(flutter_texture_id, width, height, pixel_format, handles)
    }

    /// Registers an external GPU texture surface backed by explicit 3-slot native handles.
    pub fn register_external_surface(
        &mut self,
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> BridgeResult<SurfaceDescriptor> {
        validate_surface_dimensions(width, height)?;
        let ring = TripleBufferSwapRing::new(width, height, pixel_format.to_render_format(), handles)
            .map_err(|err| BridgeError::CodecError(err.to_string()))?;
        let surface_id = self.next_surface_id;
        self.next_surface_id += 1;
        let descriptor = SurfaceDescriptor {
            surface_id,
            flutter_texture_id,
            width,
            height,
            pixel_format,
            state: SurfaceState::Active,
            generation: ring.generation(),
            frames_presented: 0,
        };
        self.surfaces.insert(surface_id, descriptor.clone());
        self.slots.insert(
            surface_id,
            SurfaceRingState { ring, rgba_staging: Vec::new(), last_timestamp_ms: 0, has_frame: false },
        );
        Ok(descriptor)
    }

    /// Registers an external zero-copy GPU texture handle for Flutter `SurfaceProducer`.
    pub fn register_texture(
        &mut self,
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
    ) -> BridgeResult<SurfaceDescriptor> {
        self.register_surface(flutter_texture_id, width, height, pixel_format)
    }

    /// Handles Android `onSurfaceCleanup`: invalidates the swap ring generation and blocks writes.
    pub fn on_surface_cleanup(&mut self, surface_id: u64) -> BridgeResult<SurfaceDescriptor> {
        let surface = self.get_mut_checked(surface_id)?;
        if surface.state == SurfaceState::Destroyed {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id,
                operation: "on_surface_cleanup",
                state: surface.state.as_str(),
            });
        }
        surface.state = SurfaceState::PausedNeedsRecreate;
        let snapshot = surface.clone();
        if let Some(slot) = self.slots.get_mut(&surface_id) {
            let _ = slot.ring.invalidate_generation();
            slot.rgba_staging.clear();
            slot.has_frame = false;
        }
        Ok(snapshot)
    }

    /// Handles Android `onSurfaceAvailable`: bumps generation and re-enables GPU frame submission.
    pub fn on_surface_available(
        &mut self,
        surface_id: u64,
        width: u32,
        height: u32,
    ) -> BridgeResult<SurfaceDescriptor> {
        let handles = self
            .slots
            .get(&surface_id)
            .map(|s| {
                let slots = s.ring.slots();
                [
                    slots[0].handle.resized_for(width, height),
                    slots[1].handle.resized_for(width, height),
                    slots[2].handle.resized_for(width, height),
                ]
            })
            .unwrap_or([NativeTextureHandle::HeadlessRgba { width, height }; SWAP_RING_SLOTS]);
        self.on_surface_available_with_handles(surface_id, width, height, handles)
    }

    /// Resumes a paused surface on `generation + 1` with fresh platform-native texture handles.
    pub fn on_surface_available_with_handles(
        &mut self,
        surface_id: u64,
        width: u32,
        height: u32,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> BridgeResult<SurfaceDescriptor> {
        validate_surface_dimensions(width, height)?;
        let surface = self.get_mut_checked(surface_id)?;
        if surface.state == SurfaceState::Destroyed {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id,
                operation: "on_surface_available",
                state: surface.state.as_str(),
            });
        }
        surface.width = width;
        surface.height = height;
        surface.generation += 1;
        surface.state = SurfaceState::Active;
        let snapshot = surface.clone();
        if let Some(slot) = self.slots.get_mut(&surface_id) {
            slot.ring
                .resume_generation(width, height, handles)
                .map_err(|err| BridgeError::CodecError(err.to_string()))?;
            slot.rgba_staging.clear();
            slot.has_frame = false;
        }
        Ok(snapshot)
    }

    /// Resizes an active surface (e.g., orientation change or split view).
    pub fn resize_surface(&mut self, surface_id: u64, width: u32, height: u32) -> BridgeResult<SurfaceDescriptor> {
        validate_surface_dimensions(width, height)?;
        let surface = self.get_mut_checked(surface_id)?;
        if surface.state != SurfaceState::Active {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id,
                operation: "resize_surface",
                state: surface.state.as_str(),
            });
        }
        surface.width = width;
        surface.height = height;
        let snapshot = surface.clone();
        if let Some(slot) = self.slots.get_mut(&surface_id) {
            slot.ring
                .resize_active(width, height)
                .map_err(|err| BridgeError::CodecError(err.to_string()))?;
            slot.rgba_staging.clear();
            slot.has_frame = false;
        }
        Ok(snapshot)
    }

    /// Resizes an active external GPU texture and invalidates any stale frame buffer.
    pub fn resize_texture(&mut self, surface_id: u64, width: u32, height: u32) -> BridgeResult<SurfaceDescriptor> {
        self.resize_surface(surface_id, width, height)
    }

    /// Records a frame presentation tick; fails closed if the surface is paused or destroyed.
    pub fn present_frame(&mut self, surface_id: u64) -> BridgeResult<SurfaceDescriptor> {
        let surface = self.get_mut_checked(surface_id)?;
        if surface.state != SurfaceState::Active {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id,
                operation: "present_frame",
                state: surface.state.as_str(),
            });
        }
        surface.frames_presented += 1;
        Ok(surface.clone())
    }

    /// Presents an RGBA8 pixel buffer through the surface's triple-buffer swap ring.
    pub fn present_frame_rgba(
        &mut self,
        surface_id: u64,
        rgba_pixels: &[u8],
        timestamp_ms: u64,
    ) -> BridgeResult<SurfaceDescriptor> {
        let surface = self.get_mut_checked(surface_id)?;
        if surface.state != SurfaceState::Active {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id,
                operation: "present_frame_rgba",
                state: surface.state.as_str(),
            });
        }
        let bpp = surface.pixel_format.bytes_per_pixel();
        let expected = (surface.width as usize)
            .checked_mul(surface.height as usize)
            .and_then(|px| px.checked_mul(bpp))
            .ok_or(BridgeError::InvalidDimensions { width: surface.width, height: surface.height })?;
        if rgba_pixels.len() != expected {
            return Err(BridgeError::InvalidBufferLength { expected, actual: rgba_pixels.len() });
        }
        let slot = self.slots.get_mut(&surface_id).ok_or(BridgeError::UnknownSurface { surface_id })?;
        if bpp == 4 {
            let write_slot = slot
                .ring
                .acquire_write_slot()
                .map_err(|err| BridgeError::CodecError(err.to_string()))?;
            let (idx, generation) = (write_slot.slot_index, write_slot.generation);
            write_slot.write_rgba_bytes(rgba_pixels);
            slot.ring.commit_slot(idx, generation).map_err(|err| BridgeError::CodecError(err.to_string()))?;
            let _ = slot.ring.acquire_display_slot().map_err(|err| BridgeError::CodecError(err.to_string()))?;
        } else {
            slot.rgba_staging.resize(expected, 0);
            slot.rgba_staging.copy_from_slice(rgba_pixels);
        }
        slot.last_timestamp_ms = timestamp_ms;
        slot.has_frame = true;

        let surface = self.get_mut_checked(surface_id)?;
        surface.frames_presented += 1;
        Ok(surface.clone())
    }

    /// Returns a zero-copy borrow of the most recently presented RGBA frame for `surface_id`.
    pub fn latest_frame_rgba(&self, surface_id: u64) -> BridgeResult<Option<(&[u8], u64)>> {
        let _ = self.get(surface_id)?;
        Ok(self.slots.get(&surface_id).and_then(|slot| {
            if !slot.has_frame {
                return None;
            }
            if let Some(bytes) = slot.ring.current_display_slot().and_then(|s| s.rgba_staging.as_deref()) {
                return Some((bytes, slot.last_timestamp_ms));
            }
            Some((slot.rgba_staging.as_slice(), slot.last_timestamp_ms))
        }))
    }

    /// Returns a read-only reference to the [`TripleBufferSwapRing`] bound to `surface_id`.
    pub fn swap_ring(&self, surface_id: u64) -> BridgeResult<&TripleBufferSwapRing> {
        self.slots.get(&surface_id).map(|s| &s.ring).ok_or(BridgeError::UnknownSurface { surface_id })
    }

    /// Returns a mutable reference to the [`TripleBufferSwapRing`] bound to `surface_id`.
    pub fn swap_ring_mut(&mut self, surface_id: u64) -> BridgeResult<&mut TripleBufferSwapRing> {
        self.slots.get_mut(&surface_id).map(|s| &mut s.ring).ok_or(BridgeError::UnknownSurface { surface_id })
    }

    /// Permanently destroys a surface handle, invalidates its swap ring, and frees buffers.
    pub fn destroy_surface(&mut self, surface_id: u64) -> BridgeResult<SurfaceDescriptor> {
        let surface = self.get_mut_checked(surface_id)?;
        surface.state = SurfaceState::Destroyed;
        let snapshot = surface.clone();
        if let Some(slot) = self.slots.get_mut(&surface_id) {
            let _ = slot.ring.invalidate_generation();
            slot.rgba_staging = Vec::new();
            slot.has_frame = false;
        }
        Ok(snapshot)
    }

    /// Releases an external GPU texture handle and reclaims its staging buffer immediately.
    pub fn release_texture(&mut self, surface_id: u64) -> BridgeResult<SurfaceDescriptor> {
        self.destroy_surface(surface_id)
    }

    /// Returns a read-only descriptor for `surface_id`.
    pub fn get(&self, surface_id: u64) -> BridgeResult<&SurfaceDescriptor> {
        self.surfaces.get(&surface_id).ok_or(BridgeError::UnknownSurface { surface_id })
    }

    fn get_mut_checked(&mut self, surface_id: u64) -> BridgeResult<&mut SurfaceDescriptor> {
        self.surfaces.get_mut(&surface_id).ok_or(BridgeError::UnknownSurface { surface_id })
    }
}

static GLOBAL_SURFACE_REGISTRY: OnceLock<Mutex<SurfaceProducerRegistry>> = OnceLock::new();

fn global_registry() -> &'static Mutex<SurfaceProducerRegistry> {
    GLOBAL_SURFACE_REGISTRY.get_or_init(|| Mutex::new(SurfaceProducerRegistry::new()))
}

fn run_surface_ffi<F>(panic_msg: &str, f: F) -> *mut c_char
where
    F: FnOnce(&mut SurfaceProducerRegistry) -> BridgeResult<SurfaceDescriptor>,
{
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut registry) = global_registry().lock() else {
            return error_json("surface registry lock poisoned");
        };
        match f(&mut registry) {
            Ok(desc) => into_c_string(&json!({ "ok": true, "surface": desc }).to_string()),
            Err(err) => error_json(&err.to_string()),
        }
    }))
    .unwrap_or_else(|_| error_json(panic_msg))
}

/// Registers an external Flutter `SurfaceProducer` / `TextureRegistry` GPU texture handle.
/// `pixel_format_code`: `0` = `Rgba8UnormSrgb`, `1` = `Bgra8UnormSrgb`, `2` = `Rgba16Float`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_register(
    flutter_texture_id: i64,
    width: u32,
    height: u32,
    pixel_format_code: u32,
) -> *mut c_char {
    let Some(pixel_format) = SurfacePixelFormat::from_ffi_code(pixel_format_code) else {
        return error_json(&format!("unsupported pixel_format_code {pixel_format_code}"));
    };
    run_surface_ffi("internal panic during surface registration", |reg| {
        reg.register_texture(flutter_texture_id, width, height, pixel_format)
    })
}

/// Resizes an active external GPU texture surface by `surface_id`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_resize(surface_id: u64, width: u32, height: u32) -> *mut c_char {
    run_surface_ffi("internal panic during surface resize", |reg| {
        reg.resize_texture(surface_id, width, height)
    })
}

/// Presents an RGBA8 frame buffer onto an active external GPU texture surface.
///
/// # Safety
/// `rgba_ptr` must be null or point to at least `rgba_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_surface_present_rgba(
    surface_id: u64,
    rgba_ptr: *const u8,
    rgba_len: usize,
    timestamp_ms: u64,
) -> *mut c_char {
    if rgba_ptr.is_null() {
        return error_json("null rgba_ptr pointer");
    }
    if rgba_len == 0 || rgba_len > MAX_SURFACE_RGBA_BYTES || rgba_len > isize::MAX as usize {
        return error_json(&format!("invalid rgba_len {rgba_len}: must be in 1..={MAX_SURFACE_RGBA_BYTES}"));
    }
    // SAFETY: Non-null pointer and bounded length validated above; caller guarantees readable bytes.
    let pixels = unsafe { std::slice::from_raw_parts(rgba_ptr, rgba_len) };
    run_surface_ffi("internal panic during surface frame presentation", |reg| {
        reg.present_frame_rgba(surface_id, pixels, timestamp_ms)
    })
}

/// Releases an external GPU texture surface by `surface_id` and reclaims its buffer.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_release(surface_id: u64) -> *mut c_char {
    run_surface_ffi("internal panic during surface release", |reg| {
        reg.release_texture(surface_id)
    })
}
