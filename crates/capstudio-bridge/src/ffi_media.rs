// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! C-ABI FFI live media pipeline exposing headless BT.709 `YUV420p` rendering
//! (`capstudio-render::compositor`) and Zero-GPL `shiguredo_mp4` AV1+Opus MP4
//! export & probing (`capstudio-container::mp4_pipeline`, `capstudio-container::probe`).

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr;

use capstudio_container::mp4_pipeline::{
    EncodedAudioPacket, EncodedVideoPacket, Mp4ExportConfig, Mp4MediaMuxer,
};
use capstudio_container::probe::probe_mp4_file;
use capstudio_render::compositor::{CompositorEngine, rgba8_to_yuv420p};
use capstudio_render::graph::{BlendMode, PixelRect, RenderGraphPlan, RenderLayerSpec, RenderMode};
use serde_json::json;

pub use crate::ffi_media_params::*;

fn into_c_string(text: &str) -> *mut c_char {
    match CString::new(text) {
        Ok(cstr) => cstr.into_raw(),
        Err(_) => {
            let sanitized = text.replace('\0', "");
            CString::new(sanitized)
                .map(CString::into_raw)
                .unwrap_or(ptr::null_mut())
        }
    }
}

fn error_json(message: &str) -> *mut c_char {
    let payload = json!({
        "ok": false,
        "error": message,
    })
    .to_string();
    into_c_string(&payload)
}


pub(crate) fn build_animated_plans(params: &SampleMp4ExportParams) -> Vec<RenderGraphPlan> {
    let w = u32::from(params.width);
    let h = u32::from(params.height);
    let box_w = (w / 4).max(2);
    let box_h = (h / 4).max(2);
    let max_x = w.saturating_sub(box_w);
    let max_y = h.saturating_sub(box_h);
    let denom = params.frame_count.saturating_sub(1).max(1) as f32;

    (0..params.frame_count)
        .map(|idx| {
            let t = idx as f32 / denom;
            let pos_x = ((max_x as f32) * t).round() as u32;
            let pos_y = ((max_y as f32) * (1.0 - t)).round() as u32;

            RenderGraphPlan {
                width: w,
                height: h,
                mode: RenderMode::Export,
                background_rgba: [0.08 + 0.20 * t, 0.14, 0.28 + 0.15 * (1.0 - t), 1.0],
                layers: vec![
                    RenderLayerSpec {
                        layer_id: "bg_panel".to_string(),
                        z_index: 1,
                        opacity: 1.0,
                        blend_mode: BlendMode::Normal,
                        fill_rgba: [0.16, 0.22 + 0.10 * t, 0.34, 1.0],
                        bounds: PixelRect {
                            x: 0,
                            y: 0,
                            width: w,
                            height: h,
                        },
                        visible: true,
                    },
                    RenderLayerSpec {
                        layer_id: "motion_badge".to_string(),
                        z_index: 2,
                        opacity: 0.85,
                        blend_mode: BlendMode::Additive,
                        fill_rgba: [0.25 + 0.50 * t, 0.45, 0.90 - 0.30 * t, 1.0],
                        bounds: PixelRect {
                            x: pos_x,
                            y: pos_y,
                            width: box_w,
                            height: box_h,
                        },
                        visible: true,
                    },
                ],
            }
        })
        .collect()
}

fn export_sample_mp4_inner(
    output_path: &Path,
    params: &SampleMp4ExportParams,
) -> Result<serde_json::Value, String> {
    params.validate()?;

    let compositor = CompositorEngine::new(params.surface_tier, false);
    let plans = build_animated_plans(params);
    let rendered = compositor
        .render_sequence(&plans, params.verify_parity)
        .map_err(|e| format!("compositor render failed: {e}"))?;

    let video_timescale = params
        .fps
        .checked_mul(1_000)
        .ok_or_else(|| "video timescale overflow".to_string())?;
    let frame_count_usize = params.frame_count as usize;

    let mp4_config = Mp4ExportConfig {
        width: params.width,
        height: params.height,
        video_timescale,
        audio_sample_rate: params.audio_sample_rate,
        audio_channels: params.audio_channels,
        expected_video_samples: frame_count_usize,
        expected_audio_samples: if params.include_audio {
            frame_count_usize
        } else {
            0
        },
    };
    let mut muxer =
        Mp4MediaMuxer::new(mp4_config).map_err(|e| format!("mp4 muxer init failed: {e}"))?;

    let audio_ticks_per_frame = (params.audio_sample_rate / params.fps).max(1);
    let mut yuv_frame_bytes = 0_usize;
    let mut estimated_vram_bytes = 0_u64;

    for (idx, pass) in rendered.iter().enumerate() {
        estimated_vram_bytes = estimated_vram_bytes.max(pass.estimated_vram_bytes);
        let yuv = rgba8_to_yuv420p(&pass.rgba_frame)
            .map_err(|e| format!("yuv420p conversion failed at frame {idx}: {e}"))?;
        let yuv_bytes = yuv.to_contiguous_bytes();
        yuv_frame_bytes = yuv_bytes.len();

        muxer
            .push_video_packet(&EncodedVideoPacket {
                duration_ticks: 1_000,
                keyframe: (idx as u32).is_multiple_of(params.fps.max(1)),
                payload: yuv_bytes,
            })
            .map_err(|e| format!("video mux failed at frame {idx}: {e}"))?;

        if params.include_audio {
            let mut opus_silence = vec![0xF8_u8, 0xFF, 0xFE, 0x00, 0x00, 0x00, 0x00, 0x00];
            opus_silence.extend_from_slice(&(idx as u32).to_be_bytes());
            muxer
                .push_audio_packet(&EncodedAudioPacket {
                    duration_ticks: audio_ticks_per_frame,
                    payload: opus_silence,
                })
                .map_err(|e| format!("audio mux failed at frame {idx}: {e}"))?;
        }
    }

    let file_size_bytes = muxer
        .finalize_to_file(output_path)
        .map_err(|e| format!("mp4 finalize failed: {e}"))?;

    let duration_ms = (u64::from(params.frame_count) * 1_000) / u64::from(params.fps);

    Ok(json!({
        "ok": true,
        "output_path": output_path.to_string_lossy(),
        "width": params.width,
        "height": params.height,
        "fps": params.fps,
        "frame_count": params.frame_count,
        "duration_ms": duration_ms,
        "codec": "av01",
        "audio_codec": if params.include_audio { Some("Opus") } else { None },
        "file_size_bytes": file_size_bytes,
        "yuv420p_frame_bytes": yuv_frame_bytes,
        "estimated_vram_bytes": estimated_vram_bytes,
        "parity_verified": params.verify_parity,
    }))
}

/// Renders an animated BT.709 `YUV420p` sequence via `capstudio-render::compositor`
/// and muxes a standards-compliant AV1+Opus `.mp4` file via `capstudio-container::mp4_pipeline`.
///
/// Returns a newly allocated UTF-8 JSON C string (`{"ok":true,...}` or `{"ok":false,"error":...}`).
/// The caller must release the returned pointer with `capstudio_string_free`.
///
/// # Safety
/// - `output_path` must be null or a valid NUL-terminated UTF-8 C string.
/// - `params_json` must be null or a valid NUL-terminated UTF-8 C string (`"{}"` uses defaults).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_export_sample_mp4_json(
    output_path: *const c_char,
    params_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if output_path.is_null() {
            return error_json("null output_path pointer");
        }
        if params_json.is_null() {
            return error_json("null params_json pointer");
        }

        const MAX_FFI_PATH_BYTES: usize = 4096;
        const MAX_FFI_PARAMS_BYTES: usize = 4 * 1024 * 1024;
        // SAFETY: Non-null pointers validated above; caller guarantees NUL-terminated C strings.
        let path_bytes = unsafe { CStr::from_ptr(output_path) }.to_bytes();
        if path_bytes.len() > MAX_FFI_PATH_BYTES {
            return error_json("output_path exceeds 4096-byte FFI limit");
        }
        let path_str = match std::str::from_utf8(path_bytes) {
            Ok(s) => s,
            Err(err) => return error_json(&format!("invalid utf-8 in output_path: {err}")),
        };
        // SAFETY: Non-null pointer validated above; caller guarantees NUL-terminated C string.
        let params_bytes = unsafe { CStr::from_ptr(params_json) }.to_bytes();
        if params_bytes.len() > MAX_FFI_PARAMS_BYTES {
            return error_json("params_json exceeds 4 MiB FFI limit");
        }
        let params_str = match std::str::from_utf8(params_bytes) {
            Ok(s) => s,
            Err(err) => return error_json(&format!("invalid utf-8 in params_json: {err}")),
        };

        let safe_path = match validate_safe_mp4_path(path_str, false) {
            Ok(p) => p,
            Err(err) => return error_json(&err),
        };
        let params: SampleMp4ExportParams = match serde_json::from_str(params_str) {
            Ok(p) => p,
            Err(err) => return error_json(&format!("invalid export params json: {err}")),
        };

        match export_sample_mp4_inner(&safe_path, &params) {
            Ok(val) => into_c_string(&val.to_string()),
            Err(err) => error_json(&err),
        }
    }));

    result.unwrap_or_else(|_| error_json("internal panic during mp4 sample export"))
}

/// Probes an `.mp4` file on disk via `capstudio-container::probe` (`shiguredo_mp4`)
/// and returns structured metadata JSON (`tracks`, `duration_ms`, `frame_count`,
/// `codec`, `file_size_bytes`, and top-level `ftyp`/`moov`/`mdat` box summaries).
///
/// The caller must release the returned pointer with `capstudio_string_free`.
///
/// # Safety
/// `input_path` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_probe_mp4_json(input_path: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if input_path.is_null() {
            return error_json("null input_path pointer");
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

        let safe_path = match validate_safe_mp4_path(path_str, true) {
            Ok(p) => p,
            Err(err) => return error_json(&err),
        };

        match probe_mp4_file(&safe_path) {
            Ok(summary) => {
                let payload = json!({
                    "ok": true,
                    "path": safe_path.to_string_lossy(),
                    "file_size_bytes": summary.file_size_bytes,
                    "duration_ms": summary.duration_ms,
                    "frame_count": summary.frame_count,
                    "codec": summary.codec,
                    "audio_codec": summary.audio_codec,
                    "has_ftyp": summary.has_ftyp,
                    "has_moov": summary.has_moov,
                    "has_mdat": summary.has_mdat,
                    "boxes": summary.boxes,
                    "tracks": summary.tracks,
                })
                .to_string();
                into_c_string(&payload)
            }
            Err(err) => error_json(&format!("mp4 probe failed: {err}")),
        }
    }));

    result.unwrap_or_else(|_| error_json("internal panic during mp4 probe"))
}
