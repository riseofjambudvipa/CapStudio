// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! C-ABI live media preview RGBA8 pixel-buffer rendering (`capstudio-render`) and
//! multi-resolution audio waveform peak extraction (`capstudio-audio` / `symphonia`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Component, Path, PathBuf};

use capstudio_audio::{decode_audio_file, extract_waveform_peaks};
use capstudio_render::budget::RenderSurfaceTier;
use capstudio_render::compositor::CompositorEngine;
use capstudio_render::graph::{
    BlendMode, PixelRect, RenderGraphPlan, RenderLayerSpec, RenderMode,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::surface_lifecycle::{MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH};

/// Status code: caller provided a null output buffer pointer.
pub const RENDER_ERR_NULL_BUFFER: i64 = -1;
/// Status code: width or height is zero, exceeds 8K bounds, or overflows byte count.
pub const RENDER_ERR_INVALID_DIMENSIONS: i64 = -2;
/// Status code: caller output buffer length is smaller than `width * height * 4`.
pub const RENDER_ERR_BUFFER_TOO_SMALL: i64 = -3;
/// Status code: optional `scene_json` is not valid UTF-8 or failed deserialization.
pub const RENDER_ERR_INVALID_SCENE_JSON: i64 = -4;
/// Status code: `capstudio-render` compositor rejected or failed the render pass.
pub const RENDER_ERR_COMPOSITOR_FAILED: i64 = -5;
/// Status code: an internal panic was caught at the FFI boundary.
pub const RENDER_ERR_INTERNAL_PANIC: i64 = -99;

const MAX_WAVEFORM_BUCKETS: u32 = 16_384;
const MAX_SCENE_JSON_BYTES: usize = 4 * 1024 * 1024;
const MAX_PREVIEW_LAYERS: usize = 256;
const ALLOWED_AUDIO_EXTENSIONS: &[&str] = &[
    "wav", "flac", "mp3", "ogg", "aac", "m4a", "mp4", "opus", "aiff", "aif", "webm", "mkv",
];

/// Optional JSON scene and style specification accepted by [`capstudio_render_frame_rgba`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewSceneSpec {
    /// Background color in linear RGBA `[0.0, 1.0]`.
    #[serde(default)]
    pub background_rgba: Option<[f32; 4]>,
    /// Optional accent badge RGBA color `[0.0, 1.0]` when using the default animated scene.
    #[serde(default)]
    pub accent_rgba: Option<[f32; 4]>,
    /// Hardware VRAM budget tier for the preview compositor.
    #[serde(default = "default_preview_tier")]
    pub surface_tier: RenderSurfaceTier,
    /// Optional explicit compositor layers overriding the default animated preview layers.
    #[serde(default)]
    pub layers: Option<Vec<RenderLayerSpec>>,
}

const fn default_preview_tier() -> RenderSurfaceTier {
    RenderSurfaceTier::DesktopStandard
}

impl Default for PreviewSceneSpec {
    fn default() -> Self {
        Self {
            background_rgba: None,
            accent_rgba: None,
            surface_tier: default_preview_tier(),
            layers: None,
        }
    }
}

fn validate_rgba_color(rgba: [f32; 4]) -> bool {
    rgba.iter().all(|c| c.is_finite() && (0.0..=1.0).contains(c))
}

fn build_preview_plan(
    width: u32,
    height: u32,
    timestamp_ms: u64,
    spec: &PreviewSceneSpec,
) -> Result<RenderGraphPlan, &'static str> {
    let phase = ((timestamp_ms % 4_000) as f32) / 4_000.0;
    let background_rgba = spec
        .background_rgba
        .unwrap_or([0.08 + 0.16 * phase, 0.12, 0.24 + 0.14 * (1.0 - phase), 1.0]);
    if !validate_rgba_color(background_rgba) {
        return Err("background_rgba components must be finite values in [0.0, 1.0]");
    }

    let layers = if let Some(custom_layers) = &spec.layers {
        if custom_layers.len() > MAX_PREVIEW_LAYERS {
            return Err("custom preview layer count exceeds maximum (256)");
        }
        custom_layers.clone()
    } else {
        let accent_rgba = spec
            .accent_rgba
            .unwrap_or([0.25 + 0.50 * phase, 0.45, 0.90 - 0.30 * phase, 1.0]);
        if !validate_rgba_color(accent_rgba) {
            return Err("accent_rgba components must be finite values in [0.0, 1.0]");
        }
        let box_w = (width / 4).max(1);
        let box_h = (height / 4).max(1);
        let max_x = width.saturating_sub(box_w);
        let max_y = height.saturating_sub(box_h);
        let pos_x = ((max_x as f32) * phase).round() as u32;
        let pos_y = ((max_y as f32) * (1.0 - phase)).round() as u32;

        vec![
            RenderLayerSpec {
                layer_id: "preview_bg".to_string(),
                z_index: 1,
                opacity: 1.0,
                blend_mode: BlendMode::Normal,
                fill_rgba: [0.14, 0.18 + 0.08 * phase, 0.30, 1.0],
                bounds: PixelRect {
                    x: 0,
                    y: 0,
                    width,
                    height,
                },
                visible: true,
            },
            RenderLayerSpec {
                layer_id: "preview_playhead_badge".to_string(),
                z_index: 2,
                opacity: 0.90,
                blend_mode: BlendMode::Additive,
                fill_rgba: accent_rgba,
                bounds: PixelRect {
                    x: pos_x,
                    y: pos_y,
                    width: box_w,
                    height: box_h,
                },
                visible: true,
            },
        ]
    };

    Ok(RenderGraphPlan {
        width,
        height,
        mode: RenderMode::Preview,
        background_rgba,
        layers,
    })
}

/// Renders a live `RGBA8` preview frame via `capstudio-render::compositor` for `(width, height,
/// timestamp_ms)` and optional `scene_json` into the caller-provided `out_buf`.
///
/// Returns the exact number of bytes written (`width * height * 4 > 0`) on success, or a
/// negative `RENDER_ERR_*` status code on failure.
///
/// # Safety
/// - `scene_json` must be null or a valid NUL-terminated UTF-8 C string.
/// - `out_buf` must be null or point to at least `out_buf_len` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_render_frame_rgba(
    width: u32,
    height: u32,
    timestamp_ms: u64,
    scene_json: *const c_char,
    out_buf: *mut u8,
    out_buf_len: usize,
) -> i64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if out_buf.is_null() {
            return RENDER_ERR_NULL_BUFFER;
        }
        if width == 0
            || height == 0
            || width > MAX_SURFACE_WIDTH
            || height > MAX_SURFACE_HEIGHT
        {
            return RENDER_ERR_INVALID_DIMENSIONS;
        }
        let Some(pixel_count) = (width as usize).checked_mul(height as usize) else {
            return RENDER_ERR_INVALID_DIMENSIONS;
        };
        let Some(required_bytes) = pixel_count.checked_mul(4) else {
            return RENDER_ERR_INVALID_DIMENSIONS;
        };
        let Ok(required_bytes_i64) = i64::try_from(required_bytes) else {
            return RENDER_ERR_INVALID_DIMENSIONS;
        };
        if out_buf_len < required_bytes {
            return RENDER_ERR_BUFFER_TOO_SMALL;
        }

        let spec = if scene_json.is_null() {
            PreviewSceneSpec::default()
        } else {
            // SAFETY: Non-null pointer checked above; caller guarantees NUL-terminated C string.
            let raw_cstr = unsafe { CStr::from_ptr(scene_json) };
            if raw_cstr.to_bytes().len() > MAX_SCENE_JSON_BYTES {
                return RENDER_ERR_INVALID_SCENE_JSON;
            }
            let Ok(raw) = raw_cstr.to_str() else {
                return RENDER_ERR_INVALID_SCENE_JSON;
            };
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                PreviewSceneSpec::default()
            } else {
                match serde_json::from_str::<PreviewSceneSpec>(trimmed) {
                    Ok(parsed) => parsed,
                    Err(_) => return RENDER_ERR_INVALID_SCENE_JSON,
                }
            }
        };

        let Ok(plan) = build_preview_plan(width, height, timestamp_ms, &spec) else {
            return RENDER_ERR_INVALID_SCENE_JSON;
        };

        let compositor = CompositorEngine::new(spec.surface_tier, false);
        let Ok(pass) = compositor.render_pass(&plan) else {
            return RENDER_ERR_COMPOSITOR_FAILED;
        };
        if pass.rgba_frame.pixels.len() != required_bytes {
            return RENDER_ERR_COMPOSITOR_FAILED;
        }

        // SAFETY: `out_buf` is non-null and `out_buf_len >= required_bytes` was verified above.
        let dst = unsafe { std::slice::from_raw_parts_mut(out_buf, required_bytes) };
        dst.copy_from_slice(&pass.rgba_frame.pixels);
        required_bytes_i64
    }));

    result.unwrap_or(RENDER_ERR_INTERNAL_PANIC)
}

/// Validates that `raw_path` is a safe existing audio/media file path with no traversal segments.
pub fn validate_safe_audio_path(raw_path: &str) -> Result<PathBuf, String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err("audio path must not be empty".to_string());
    }
    if trimmed.bytes().any(|b| b == 0 || b < 0x20) {
        return Err("audio path contains disallowed control characters".to_string());
    }
    for segment in trimmed.split(['/', '\\']) {
        if segment == ".." {
            return Err("path traversal segment '..' is not allowed".to_string());
        }
    }

    let path = Path::new(trimmed);
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err("path traversal component '..' is not allowed".to_string());
        }
    }

    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return Err("audio path must include a supported file extension".to_string());
    };
    if !ALLOWED_AUDIO_EXTENSIONS
        .iter()
        .any(|allowed| ext.eq_ignore_ascii_case(allowed))
    {
        return Err(format!("unsupported audio file extension '.{ext}'"));
    }

    if !path.exists() {
        return Err("audio file does not exist".to_string());
    }
    if !path.is_file() {
        return Err("audio path must reference a regular file".to_string());
    }
    Ok(path.to_path_buf())
}

/// Decodes an audio/media file via `capstudio-audio` (`symphonia`) and extracts multi-resolution
/// waveform peak buckets (`min`, `max`, `rms`) as a newly allocated UTF-8 JSON C string.
///
/// The caller must release the returned pointer with `capstudio_string_free`.
///
/// # Safety
/// `input_path` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_extract_waveform_peaks_json(
    input_path: *const c_char,
    bucket_count: u32,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if input_path.is_null() {
            return error_json("null input_path pointer");
        }
        if bucket_count == 0 || bucket_count > MAX_WAVEFORM_BUCKETS {
            return error_json(&format!(
                "invalid bucket_count {bucket_count}: must be within 1..={MAX_WAVEFORM_BUCKETS}"
            ));
        }

        const MAX_FFI_PATH_BYTES: usize = 4096;
        // SAFETY: Non-null pointer validated above; caller guarantees NUL-terminated C string.
        let path_bytes = unsafe { CStr::from_ptr(input_path) }.to_bytes();
        if path_bytes.len() > MAX_FFI_PATH_BYTES {
            return error_json("input_path exceeds 4096-byte FFI limit");
        }
        let path_str = match std::str::from_utf8(path_bytes) {
            Ok(s) => s,
            Err(err) => return error_json(&format!("invalid utf-8 in input_path: {err}")),
        };
        let safe_path = match validate_safe_audio_path(path_str) {
            Ok(p) => p,
            Err(err) => return error_json(&err),
        };

        let pcm = match decode_audio_file(&safe_path) {
            Ok(decoded) => decoded,
            Err(err) => return error_json(&format!("audio decode failed: {err}")),
        };

        let primary_peaks = match extract_waveform_peaks(&pcm, bucket_count as usize) {
            Ok(peaks) => peaks,
            Err(err) => return error_json(&format!("waveform extraction failed: {err}")),
        };

        // Multi-resolution pyramid: full detail, half resolution, quarter resolution (deduplicated).
        let mut level_counts = vec![bucket_count];
        for div in [2_u32, 4_u32] {
            let candidate = (bucket_count / div).max(1);
            if !level_counts.contains(&candidate) {
                level_counts.push(candidate);
            }
        }

        let mut levels = Vec::with_capacity(level_counts.len());
        for count in level_counts {
            let peaks = if count == bucket_count {
                primary_peaks.clone()
            } else {
                match extract_waveform_peaks(&pcm, count as usize) {
                    Ok(p) => p,
                    Err(err) => {
                        return error_json(&format!(
                            "multi-resolution waveform extraction failed at {count} buckets: {err}"
                        ));
                    }
                }
            };
            levels.push(json!({
                "bucket_count": count,
                "peaks": peaks,
            }));
        }

        let duration_ms = (pcm.duration_secs() * 1_000.0).round() as u64;
        let payload = json!({
            "ok": true,
            "path": safe_path.to_string_lossy(),
            "sample_rate": pcm.sample_rate,
            "channels": pcm.channels,
            "frame_count": pcm.frame_count(),
            "duration_ms": duration_ms,
            "bucket_count": bucket_count,
            "peaks": primary_peaks,
            "levels": levels,
        })
        .to_string();
        into_c_string(&payload)
    }));

    result.unwrap_or_else(|_| error_json("internal panic during waveform peak extraction"))
}
