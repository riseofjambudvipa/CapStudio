// SPDX-License-Identifier: Apache-2.0

//! Mobile & Web zero-copy external texture backends (M10.3):
//! - [`AndroidSurfaceProducerState`]: `onSurfaceAvailable` / `onSurfaceCleanup` generation
//!   fencing with strict `AHardwareBuffer` handle validation.
//! - [`IosMetalPauseGuard`]: `UIApplicationWillResignActive` / `DidBecomeActive` GPU submit
//!   blocker preventing iOS Metal background kills, with generation bump on foreground resume.
//! - [`WebCanvasSurfaceNegotiator`]: deterministic `WebGPU -> WebGL2 -> HeadlessRgba`
//!   negotiation with strict `HtmlElementView` canvas ID sanitization.

use capstudio_render::external_texture::{
    ExternalTextureTarget, NativeTextureHandle, SWAP_RING_SLOTS, TripleBufferSwapRing,
};
use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};
use crate::surface_lifecycle::{
    SurfaceDescriptor, SurfacePixelFormat, SurfaceProducerRegistry, SurfaceState,
    validate_surface_dimensions,
};

/// Maximum permitted length for a DOM `HtmlElementView` canvas element ID.
pub const MAX_HTML_CANVAS_ID_LEN: usize = 64;

fn compliance_err(platform: &'static str, reason: String) -> BridgeError {
    BridgeError::PlatformComplianceFailed { platform, reason }
}

fn validate_ptr_stride_slots(
    platform: &'static str,
    kind: &'static str,
    width: u32,
    pixel_format: SurfacePixelFormat,
    slots: [(u64, u32); SWAP_RING_SLOTS],
) -> BridgeResult<()> {
    let bpp = pixel_format.bytes_per_pixel() as u32;
    let min_stride = width
        .checked_mul(bpp)
        .ok_or(BridgeError::InvalidDimensions { width, height: 1 })?;
    let mut seen_ptrs = [0_u64; SWAP_RING_SLOTS];

    for (idx, (ptr, stride)) in slots.into_iter().enumerate() {
        if ptr == 0 {
            return Err(compliance_err(platform, format!("{kind} slot {idx} has null pointer")));
        }
        if stride < min_stride || stride % bpp != 0 {
            return Err(compliance_err(
                platform,
                format!("{kind} slot {idx} stride {stride} invalid for min {min_stride} (bpp={bpp})"),
            ));
        }
        if seen_ptrs[..idx].contains(&ptr) {
            return Err(compliance_err(
                platform,
                format!("duplicate {kind} pointer 0x{ptr:x} in swap ring"),
            ));
        }
        seen_ptrs[idx] = ptr;
    }
    Ok(())
}

/// Validates 3-slot Android `AHardwareBuffer` handles against surface geometry and alignment.
pub fn validate_ahardware_buffer_handles(
    width: u32,
    pixel_format: SurfacePixelFormat,
    handles: &[NativeTextureHandle; SWAP_RING_SLOTS],
) -> BridgeResult<()> {
    let mut extracted = [(0_u64, 0_u32); SWAP_RING_SLOTS];
    for (idx, handle) in handles.iter().enumerate() {
        match *handle {
            NativeTextureHandle::AHardwareBuffer { ptr, stride } => extracted[idx] = (ptr, stride),
            _ => {
                return Err(compliance_err(
                    "android",
                    format!("slot {idx} must be NativeTextureHandle::AHardwareBuffer"),
                ));
            }
        }
    }
    validate_ptr_stride_slots("android", "AHardwareBuffer", width, pixel_format, extracted)
}

/// Validates 3-slot iOS `IOSurfaceRef` handles against surface geometry and alignment.
pub fn validate_iosurface_handles(
    width: u32,
    pixel_format: SurfacePixelFormat,
    handles: &[NativeTextureHandle; SWAP_RING_SLOTS],
) -> BridgeResult<()> {
    let mut extracted = [(0_u64, 0_u32); SWAP_RING_SLOTS];
    for (idx, handle) in handles.iter().enumerate() {
        match *handle {
            NativeTextureHandle::IoSurface { ptr, stride, .. } => extracted[idx] = (ptr, stride),
            _ => {
                return Err(compliance_err(
                    "ios",
                    format!("slot {idx} must be NativeTextureHandle::IoSurface"),
                ));
            }
        }
    }
    validate_ptr_stride_slots("ios", "IOSurface", width, pixel_format, extracted)
}

fn commit_zero_copy_ring_frame(
    registry: &mut SurfaceProducerRegistry,
    surface_id: u64,
) -> BridgeResult<u64> {
    let ring = registry.swap_ring_mut(surface_id)?;
    let slot = ring.acquire_write_slot().map_err(|e| BridgeError::CodecError(e.to_string()))?;
    let (slot_idx, generation) = (slot.slot_index, slot.generation);
    let seq = ring
        .commit_slot(slot_idx, generation)
        .map_err(|e| BridgeError::CodecError(e.to_string()))?;
    let _ = ring.acquire_display_slot().map_err(|e| BridgeError::CodecError(e.to_string()))?;
    let _ = registry.present_frame(surface_id)?;
    Ok(seq)
}

/// Android `SurfaceProducer` state machine with strict generation fencing and
/// `AHardwareBuffer` handle validation.
#[derive(Debug)]
pub struct AndroidSurfaceProducerState {
    registry: SurfaceProducerRegistry,
    surface_id: u64,
    pixel_format: SurfacePixelFormat,
    blocked_submits: u64,
}

impl AndroidSurfaceProducerState {
    /// Creates an active Android `SurfaceProducer` bound to 3 validated `AHardwareBuffer` slots.
    pub fn new(
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> BridgeResult<Self> {
        validate_surface_dimensions(width, height)?;
        validate_ahardware_buffer_handles(width, pixel_format, &handles)?;
        let mut registry = SurfaceProducerRegistry::new();
        let desc = registry.register_external_surface(
            flutter_texture_id,
            width,
            height,
            pixel_format,
            handles,
        )?;
        Ok(Self { registry, surface_id: desc.surface_id, pixel_format, blocked_submits: 0 })
    }

    /// Handles Android `onSurfaceCleanup`: invalidates the swap ring and blocks GPU writes.
    pub fn on_surface_cleanup(&mut self) -> BridgeResult<SurfaceDescriptor> {
        self.registry.on_surface_cleanup(self.surface_id)
    }

    /// Handles Android `onSurfaceAvailable(width, height)` with fresh `AHardwareBuffer` handles.
    pub fn on_surface_available(
        &mut self,
        width: u32,
        height: u32,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> BridgeResult<SurfaceDescriptor> {
        validate_surface_dimensions(width, height)?;
        validate_ahardware_buffer_handles(width, self.pixel_format, &handles)?;
        self.registry
            .on_surface_available_with_handles(self.surface_id, width, height, handles)
    }

    /// Submits a zero-copy GPU frame fenced to `expected_generation`.
    pub fn submit_frame(&mut self, expected_generation: u64) -> BridgeResult<u64> {
        let desc = self.registry.get(self.surface_id)?;
        if desc.state != SurfaceState::Active {
            self.blocked_submits += 1;
            return Err(BridgeError::InvalidSurfaceState {
                surface_id: self.surface_id,
                operation: "android_submit_frame",
                state: desc.state.as_str(),
            });
        }
        if expected_generation != desc.generation {
            self.blocked_submits += 1;
            return Err(BridgeError::CodecError(format!(
                "stale Android surface generation {expected_generation} (active {})",
                desc.generation
            )));
        }
        commit_zero_copy_ring_frame(&mut self.registry, self.surface_id)
    }

    /// Permanently destroys the Android surface; all subsequent operations fail closed.
    pub fn destroy(&mut self) -> BridgeResult<SurfaceDescriptor> {
        self.registry.destroy_surface(self.surface_id)
    }

    pub fn descriptor(&self) -> BridgeResult<&SurfaceDescriptor> { self.registry.get(self.surface_id) }

    #[must_use]
    pub fn generation(&self) -> u64 {
        self.registry.get(self.surface_id).map(|d| d.generation).unwrap_or(0)
    }

    #[must_use]
    pub fn state(&self) -> SurfaceState {
        self.registry.get(self.surface_id).map(|d| d.state).unwrap_or(SurfaceState::Destroyed)
    }

    #[must_use]
    pub fn is_zero_copy(&self) -> bool {
        self.registry.swap_ring(self.surface_id).map(ExternalTextureTarget::is_zero_copy).unwrap_or(false)
    }

    #[must_use]
    pub const fn blocked_submits(&self) -> u64 { self.blocked_submits }
}

/// iOS `UIApplication` lifecycle state tracked by [`IosMetalPauseGuard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IosAppLifecycleState {
    ForegroundActive,
    BackgroundPaused,
    Terminated,
}

/// iOS Metal background-pause guard modeling `UIApplicationWillResignActive` and
/// `UIApplicationDidBecomeActive` to prevent background Metal watchdog kills.
#[derive(Debug)]
pub struct IosMetalPauseGuard {
    registry: SurfaceProducerRegistry,
    surface_id: u64,
    pixel_format: SurfacePixelFormat,
    lifecycle: IosAppLifecycleState,
    blocked_submits: u64,
    pause_transitions: u64,
}

impl IosMetalPauseGuard {
    /// Creates an active iOS Metal surface guard backed by 3 validated `IOSurfaceRef` slots.
    pub fn new(
        flutter_texture_id: i64,
        width: u32,
        height: u32,
        pixel_format: SurfacePixelFormat,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> BridgeResult<Self> {
        validate_surface_dimensions(width, height)?;
        validate_iosurface_handles(width, pixel_format, &handles)?;
        let mut registry = SurfaceProducerRegistry::new();
        let desc = registry.register_external_surface(
            flutter_texture_id,
            width,
            height,
            pixel_format,
            handles,
        )?;
        Ok(Self {
            registry,
            surface_id: desc.surface_id,
            pixel_format,
            lifecycle: IosAppLifecycleState::ForegroundActive,
            blocked_submits: 0,
            pause_transitions: 0,
        })
    }

    /// Handles `UIApplicationWillResignActive` / `DidEnterBackground`, blocking all GPU submits.
    pub fn on_will_resign_active(&mut self) -> BridgeResult<SurfaceDescriptor> {
        if self.lifecycle == IosAppLifecycleState::Terminated {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id: self.surface_id,
                operation: "ios_will_resign_active",
                state: SurfaceState::Destroyed.as_str(),
            });
        }
        if self.lifecycle == IosAppLifecycleState::BackgroundPaused {
            return self.registry.get(self.surface_id).cloned();
        }
        self.lifecycle = IosAppLifecycleState::BackgroundPaused;
        self.pause_transitions += 1;
        self.registry.on_surface_cleanup(self.surface_id)
    }

    /// Handles `UIApplicationDidBecomeActive`: bumps generation and re-enables Metal submits.
    pub fn on_did_become_active(
        &mut self,
        width: u32,
        height: u32,
        handles: [NativeTextureHandle; SWAP_RING_SLOTS],
    ) -> BridgeResult<SurfaceDescriptor> {
        if self.lifecycle == IosAppLifecycleState::Terminated {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id: self.surface_id,
                operation: "ios_did_become_active",
                state: SurfaceState::Destroyed.as_str(),
            });
        }
        validate_surface_dimensions(width, height)?;
        validate_iosurface_handles(width, self.pixel_format, &handles)?;
        let desc = self.registry.on_surface_available_with_handles(
            self.surface_id,
            width,
            height,
            handles,
        )?;
        self.lifecycle = IosAppLifecycleState::ForegroundActive;
        Ok(desc)
    }

    /// Returns `true` only when foreground-active and Metal submits are permitted.
    #[must_use]
    pub fn can_submit_gpu(&self) -> bool {
        self.lifecycle == IosAppLifecycleState::ForegroundActive
            && self.registry.get(self.surface_id).is_ok_and(|d| d.state == SurfaceState::Active)
    }

    /// Guards a Metal GPU submit; fails closed while backgrounded or on stale generation.
    pub fn guard_gpu_submit(&mut self, expected_generation: u64) -> BridgeResult<u64> {
        if !self.can_submit_gpu() {
            self.blocked_submits += 1;
            let state = if self.lifecycle == IosAppLifecycleState::Terminated {
                SurfaceState::Destroyed.as_str()
            } else {
                SurfaceState::PausedNeedsRecreate.as_str()
            };
            return Err(BridgeError::InvalidSurfaceState {
                surface_id: self.surface_id,
                operation: "ios_metal_gpu_submit",
                state,
            });
        }
        let active_gen = self.registry.get(self.surface_id)?.generation;
        if expected_generation != active_gen {
            self.blocked_submits += 1;
            return Err(BridgeError::CodecError(format!(
                "stale iOS Metal generation {expected_generation} (active {active_gen})"
            )));
        }
        commit_zero_copy_ring_frame(&mut self.registry, self.surface_id)
    }

    /// Permanently terminates the iOS Metal surface guard.
    pub fn terminate(&mut self) -> BridgeResult<SurfaceDescriptor> {
        self.lifecycle = IosAppLifecycleState::Terminated;
        self.registry.destroy_surface(self.surface_id)
    }

    #[must_use]
    pub const fn lifecycle_state(&self) -> IosAppLifecycleState { self.lifecycle }
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.registry.get(self.surface_id).map(|d| d.generation).unwrap_or(0)
    }
    #[must_use]
    pub const fn blocked_submits(&self) -> u64 { self.blocked_submits }
    #[must_use]
    pub const fn pause_transitions(&self) -> u64 { self.pause_transitions }
    pub fn descriptor(&self) -> BridgeResult<&SurfaceDescriptor> { self.registry.get(self.surface_id) }
}

/// Negotiated Web canvas presentation backend tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WebCanvasBackend {
    WebGpu,
    WebGl2,
    HeadlessRgba,
}

impl WebCanvasBackend {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WebGpu => "webgpu",
            Self::WebGl2 => "webgl2",
            Self::HeadlessRgba => "headless_rgba",
        }
    }
}

/// Browser capability probe fed into [`WebCanvasSurfaceNegotiator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebCanvasCapabilities {
    pub has_webgpu: bool,
    pub has_webgl2: bool,
    pub cross_origin_isolated: bool,
    pub supports_offscreen_canvas: bool,
}

/// Outcome of negotiating a browser `HtmlElementView` canvas surface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebCanvasNegotiationResult {
    pub backend: WebCanvasBackend,
    pub html_canvas_id: String,
    pub numeric_canvas_id: u64,
    pub handle: NativeTextureHandle,
    pub width: u32,
    pub height: u32,
    pub is_zero_copy: bool,
}

impl WebCanvasNegotiationResult {
    /// Materializes a 3-slot [`TripleBufferSwapRing`] bound to the negotiated web handle.
    pub fn create_swap_ring(&self, pixel_format: SurfacePixelFormat) -> BridgeResult<TripleBufferSwapRing> {
        TripleBufferSwapRing::new(
            self.width,
            self.height,
            pixel_format.to_render_format(),
            [self.handle; SWAP_RING_SLOTS],
        )
        .map_err(|e| BridgeError::CodecError(e.to_string()))
    }
}

/// Validates an `HtmlElementView` canvas ID (`[A-Za-z][A-Za-z0-9_-]{0,63}`) and returns a
/// deterministic non-zero `u64`, rejecting empty, XSS, and control characters.
pub fn validate_html_canvas_id(canvas_id: &str) -> BridgeResult<u64> {
    let bytes = canvas_id.as_bytes();
    if bytes.is_empty() || bytes.len() > MAX_HTML_CANVAS_ID_LEN || !bytes[0].is_ascii_alphabetic() {
        return Err(compliance_err(
            "web",
            "HtmlElementView canvas ID must be 1..=64 ASCII chars starting with a letter".to_string(),
        ));
    }
    if canvas_id.chars().any(|c| c.is_control() || !(c.is_ascii_alphanumeric() || c == '_' || c == '-')) {
        return Err(compliance_err(
            "web",
            "HtmlElementView canvas ID contains disallowed or unsafe characters".to_string(),
        ));
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash = (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    Ok(if hash == 0 { 1 } else { hash })
}

/// Negotiates `WebGPU -> WebGL2 -> HeadlessRgba` canvas surfaces with strict DOM ID validation.
#[derive(Debug, Default, Clone, Copy)]
pub struct WebCanvasSurfaceNegotiator;

impl WebCanvasSurfaceNegotiator {
    /// Negotiates the highest-tier Web canvas backend supported by `capabilities`.
    pub fn negotiate(
        html_canvas_id: &str,
        width: u32,
        height: u32,
        capabilities: WebCanvasCapabilities,
    ) -> BridgeResult<WebCanvasNegotiationResult> {
        let numeric_canvas_id = validate_html_canvas_id(html_canvas_id)?;
        validate_surface_dimensions(width, height)?;
        let (backend, handle) = if capabilities.has_webgpu {
            (WebCanvasBackend::WebGpu, NativeTextureHandle::WebCanvas { canvas_id: numeric_canvas_id })
        } else if capabilities.has_webgl2 {
            (WebCanvasBackend::WebGl2, NativeTextureHandle::WebCanvas { canvas_id: numeric_canvas_id })
        } else {
            (WebCanvasBackend::HeadlessRgba, NativeTextureHandle::HeadlessRgba { width, height })
        };
        Ok(WebCanvasNegotiationResult {
            backend,
            html_canvas_id: html_canvas_id.to_string(),
            numeric_canvas_id,
            is_zero_copy: handle.is_zero_copy(),
            handle,
            width,
            height,
        })
    }
}
