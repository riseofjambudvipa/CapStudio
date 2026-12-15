// SPDX-License-Identifier: Apache-2.0

//! Android `SurfaceProducer` and cross-platform GPU texture surface lifecycle abstraction.
//!
//! Flutter's Android `TextureRegistry.SurfaceProducer` tears down native surfaces when the app
//! enters the background (`onSurfaceCleanup`) and recreates a fresh native handle when resumed
//! (`onSurfaceAvailable`). This state machine guarantees zero use-after-cleanup GPU writes and
//! exposes zero-copy RGBA external texture lifecycle hooks over the C-ABI.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{BridgeError, BridgeResult};
use crate::ffi_abi::{error_json, into_c_string};

/// Maximum supported preview/export surface width (8K UHD).
pub const MAX_SURFACE_WIDTH: u32 = 7680;

/// Maximum supported preview/export surface height (8K UHD).
pub const MAX_SURFACE_HEIGHT: u32 = 4320;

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

#[derive(Debug, Default)]
struct TextureSlot {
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

/// Deterministic registry managing Flutter `SurfaceProducer` lifecycles and external texture
/// staging buffers across all platforms.
#[derive(Debug, Default)]
pub struct SurfaceProducerRegistry {
    next_surface_id: u64,
    surfaces: BTreeMap<u64, SurfaceDescriptor>,
    slots: BTreeMap<u64, TextureSlot>,
}

impl SurfaceProducerRegistry {
    /// Creates an empty `SurfaceProducerRegistry`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_surface_id: 1,
            surfaces: BTreeMap::new(),
            slots: BTreeMap::new(),
        }
    }

    /// Registers a newly created Flutter texture surface (`onSurfaceCreated`).
    pub fn register_surface(
        &mut self,
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
    ) -> BridgeResult<SurfaceDescriptor> {
        validate_surface_dimensions(width, height)?;
        let surface_id = self.next_surface_id;
        self.next_surface_id += 1;

        let descriptor = SurfaceDescriptor {
            surface_id,
            flutter_texture_id,
            width,
            height,
            pixel_format,
            state: SurfaceState::Active,
            generation: 1,
            frames_presented: 0,
        };
        self.surfaces.insert(surface_id, descriptor.clone());
        self.slots.insert(surface_id, TextureSlot::default());
        Ok(descriptor)
    }

    /// Registers an external zero-copy GPU texture handle for Flutter `SurfaceProducer` /
    /// `TextureRegistry`.
    pub fn register_texture(
        &mut self,
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
    ) -> BridgeResult<SurfaceDescriptor> {
        self.register_surface(flutter_texture_id, width, height, pixel_format)
    }

    /// Handles Android `SurfaceProducer.Callback.onSurfaceCleanup` (app backgrounded).
    /// Immediately blocks GPU frame submission so native surface pointers are never dereferenced.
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
        Ok(surface.clone())
    }

    /// Handles Android `SurfaceProducer.Callback.onSurfaceAvailable` (app resumed).
    /// Bumps the generation counter and re-enables GPU frame submission.
    pub fn on_surface_available(
        &mut self,
        surface_id: u64,
        width: u32,
        height: u32,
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
            slot.rgba_staging.clear();
            slot.has_frame = false;
        }
        Ok(snapshot)
    }

    /// Resizes an active surface (e.g., orientation change or micro-screen split view).
    pub fn resize_surface(
        &mut self,
        surface_id: u64,
        width: u32,
        height: u32,
    ) -> BridgeResult<SurfaceDescriptor> {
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
            slot.rgba_staging.clear();
            slot.has_frame = false;
        }
        Ok(snapshot)
    }

    /// Resizes an active external GPU texture and invalidates any stale frame buffer.
    pub fn resize_texture(
        &mut self,
        surface_id: u64,
        width: u32,
        height: u32,
    ) -> BridgeResult<SurfaceDescriptor> {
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

    /// Presents an RGBA8 pixel buffer into the external texture staging slot for zero-copy
    /// consumption by Flutter's `SurfaceProducer` / `TextureRegistry`.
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
        let expected = (surface.width as usize)
            .checked_mul(surface.height as usize)
            .and_then(|px| px.checked_mul(surface.pixel_format.bytes_per_pixel()))
            .ok_or(BridgeError::InvalidDimensions {
                width: surface.width,
                height: surface.height,
            })?;
        if rgba_pixels.len() != expected {
            return Err(BridgeError::InvalidBufferLength {
                expected,
                actual: rgba_pixels.len(),
            });
        }

        surface.frames_presented += 1;
        let snapshot = surface.clone();
        let slot = self.slots.entry(surface_id).or_default();
        slot.rgba_staging.resize(expected, 0);
        slot.rgba_staging.copy_from_slice(rgba_pixels);
        slot.last_timestamp_ms = timestamp_ms;
        slot.has_frame = true;
        Ok(snapshot)
    }

    /// Returns a zero-copy borrow of the most recently presented RGBA frame for `surface_id`.
    pub fn latest_frame_rgba(&self, surface_id: u64) -> BridgeResult<Option<(&[u8], u64)>> {
        let _ = self.get(surface_id)?;
        Ok(self.slots.get(&surface_id).and_then(|slot| {
            if slot.has_frame {
                Some((slot.rgba_staging.as_slice(), slot.last_timestamp_ms))
            } else {
                None
            }
        }))
    }

    /// Permanently destroys a surface handle and frees its staging buffer. Idempotent.
    pub fn destroy_surface(&mut self, surface_id: u64) -> BridgeResult<SurfaceDescriptor> {
        let surface = self.get_mut_checked(surface_id)?;
        surface.state = SurfaceState::Destroyed;
        let snapshot = surface.clone();
        if let Some(slot) = self.slots.get_mut(&surface_id) {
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
        self.surfaces
            .get(&surface_id)
            .ok_or(BridgeError::UnknownSurface { surface_id })
    }

    fn get_mut_checked(&mut self, surface_id: u64) -> BridgeResult<&mut SurfaceDescriptor> {
        self.surfaces
            .get_mut(&surface_id)
            .ok_or(BridgeError::UnknownSurface { surface_id })
    }
}

static GLOBAL_SURFACE_REGISTRY: OnceLock<Mutex<SurfaceProducerRegistry>> = OnceLock::new();

fn global_registry() -> &'static Mutex<SurfaceProducerRegistry> {
    GLOBAL_SURFACE_REGISTRY.get_or_init(|| Mutex::new(SurfaceProducerRegistry::new()))
}

fn surface_ok_json(desc: &SurfaceDescriptor) -> *mut c_char {
    let payload = json!({
        "ok": true,
        "surface": desc,
    })
    .to_string();
    into_c_string(&payload)
}

/// Registers an external Flutter `SurfaceProducer` / `TextureRegistry` GPU texture handle.
///
/// `pixel_format_code`: `0` = `Rgba8UnormSrgb`, `1` = `Bgra8UnormSrgb`, `2` = `Rgba16Float`.
/// Returns a newly allocated UTF-8 JSON C string (`{"ok":true,"surface":{...}}`).
/// The caller must release the returned pointer with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_register(
    flutter_texture_id: i64,
    width: u32,
    height: u32,
    pixel_format_code: u32,
) -> *mut c_char {
    let result = catch_unwind(|| {
        let Some(pixel_format) = SurfacePixelFormat::from_ffi_code(pixel_format_code) else {
            return error_json(&format!("unsupported pixel_format_code {pixel_format_code}"));
        };
        let Ok(mut registry) = global_registry().lock() else {
            return error_json("surface registry lock poisoned");
        };
        match registry.register_texture(flutter_texture_id, width, height, pixel_format) {
            Ok(desc) => surface_ok_json(&desc),
            Err(err) => error_json(&err.to_string()),
        }
    });
    result.unwrap_or_else(|_| error_json("internal panic during surface registration"))
}

/// Resizes an active external GPU texture surface by `surface_id`.
///
/// The caller must release the returned pointer with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_resize(
    surface_id: u64,
    width: u32,
    height: u32,
) -> *mut c_char {
    let result = catch_unwind(|| {
        let Ok(mut registry) = global_registry().lock() else {
            return error_json("surface registry lock poisoned");
        };
        match registry.resize_texture(surface_id, width, height) {
            Ok(desc) => surface_ok_json(&desc),
            Err(err) => error_json(&err.to_string()),
        }
    });
    result.unwrap_or_else(|_| error_json("internal panic during surface resize"))
}

/// Presents an RGBA8 frame buffer onto an active external GPU texture surface.
///
/// The caller must release the returned pointer with `capstudio_string_free`.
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
    let result = catch_unwind(AssertUnwindSafe(|| {
        if rgba_ptr.is_null() {
            return error_json("null rgba_ptr pointer");
        }
        // SAFETY: Non-null pointer validated above; caller guarantees `rgba_len` readable bytes.
        let pixels = unsafe { std::slice::from_raw_parts(rgba_ptr, rgba_len) };
        let Ok(mut registry) = global_registry().lock() else {
            return error_json("surface registry lock poisoned");
        };
        match registry.present_frame_rgba(surface_id, pixels, timestamp_ms) {
            Ok(desc) => surface_ok_json(&desc),
            Err(err) => error_json(&err.to_string()),
        }
    }));
    result.unwrap_or_else(|_| error_json("internal panic during surface frame presentation"))
}

/// Releases an external GPU texture surface by `surface_id` and reclaims its buffer.
///
/// The caller must release the returned pointer with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_release(surface_id: u64) -> *mut c_char {
    let result = catch_unwind(|| {
        let Ok(mut registry) = global_registry().lock() else {
            return error_json("surface registry lock poisoned");
        };
        match registry.release_texture(surface_id) {
            Ok(desc) => surface_ok_json(&desc),
            Err(err) => error_json(&err.to_string()),
        }
    });
    result.unwrap_or_else(|_| error_json("internal panic during surface release"))
}
