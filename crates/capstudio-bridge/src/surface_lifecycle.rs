// SPDX-License-Identifier: Apache-2.0

//! Android `SurfaceProducer` and cross-platform GPU texture surface lifecycle abstraction.
//!
//! Flutter's Android `TextureRegistry.SurfaceProducer` tears down native surfaces when the app
//! enters the background (`onSurfaceCleanup`) and recreates a fresh native handle when resumed
//! (`onSurfaceAvailable`). This state machine guarantees zero use-after-cleanup GPU writes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};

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

/// Validates that surface dimensions are strictly positive and within the 8K safety ceiling.
pub fn validate_surface_dimensions(width: u32, height: u32) -> BridgeResult<()> {
    if width == 0 || height == 0 || width > MAX_SURFACE_WIDTH || height > MAX_SURFACE_HEIGHT {
        return Err(BridgeError::InvalidDimensions { width, height });
    }
    Ok(())
}

/// Deterministic registry managing Flutter `SurfaceProducer` lifecycles across all platforms.
#[derive(Debug, Default)]
pub struct SurfaceProducerRegistry {
    next_surface_id: u64,
    surfaces: BTreeMap<u64, SurfaceDescriptor>,
}

impl SurfaceProducerRegistry {
    /// Creates an empty `SurfaceProducerRegistry`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_surface_id: 1,
            surfaces: BTreeMap::new(),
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
        Ok(descriptor)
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
        Ok(surface.clone())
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
        Ok(surface.clone())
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

    /// Permanently destroys a surface handle. Idempotent if already destroyed.
    pub fn destroy_surface(&mut self, surface_id: u64) -> BridgeResult<SurfaceDescriptor> {
        let surface = self.get_mut_checked(surface_id)?;
        surface.state = SurfaceState::Destroyed;
        Ok(surface.clone())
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
