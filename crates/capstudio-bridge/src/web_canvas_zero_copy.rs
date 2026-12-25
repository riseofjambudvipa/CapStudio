// SPDX-License-Identifier: Apache-2.0

//! Web `HtmlElementView` zero-copy canvas negotiation (`WebGPU -> WebGL2 -> HeadlessRgba`).

use capstudio_render::external_texture::{
    NativeTextureHandle, SWAP_RING_SLOTS, TripleBufferSwapRing,
};
use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};
use crate::surface_lifecycle::{SurfacePixelFormat, validate_surface_dimensions};

/// Maximum permitted length for a DOM `HtmlElementView` canvas element ID.
pub const MAX_HTML_CANVAS_ID_LEN: usize = 64;

fn compliance_err(platform: &'static str, reason: String) -> BridgeError {
    BridgeError::PlatformComplianceFailed { platform, reason }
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
