// SPDX-License-Identifier: Apache-2.0

//! Panic-safe C-ABI FFI exports (`#159–#161`) for Next-Gen Vision Studio:
//! - `#159` `capstudio_cine_focus_json`: Real-time depth-of-field rack focus & 12-tap Vogel bokeh.
//! - `#160` `capstudio_intelli_search_json`: Local SQLite FTS5 + Hybrid RRF semantic media search.
//! - `#161` `capstudio_prompt_to_mask_json`: Interactive point/box segmentation & optical-flow propagation.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::commercial_safe_multimodal_models;
use capstudio_mcp::{execute_semantic_search, parse_semantic_search_request};
use capstudio_shaders::{
    CineFocusConfig, CineFocusState, apply_cine_focus_rgba8, validate_cine_focus_wgsl,
};
use capstudio_storage::{HybridRrfConfig, ProjectRecord, ProjectStore, TranscriptSegmentRecord};
use capstudio_vfx::{
    AlphaStripMemoryCache, BilateralPromptDecoder, MaskPromptSet, PromptBox, PromptMaskConfig,
    PromptPoint, PromptPointLabel, PropagationConfig, propagate_prompt_masks,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: `raw` is checked non-null above and is guaranteed by the C-ABI caller
    // to be a valid, NUL-terminated C string for the duration of this call.
    let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if bytes.is_empty() {
        return Err("empty request_json payload".to_owned());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request_json exceeds 4 MiB limit".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 request_json".to_owned())?;
    serde_json::from_str::<Value>(text).map_err(|e| format!("malformed JSON: {e}"))
}

fn run_guarded<F>(request_json: *const c_char, f: F) -> *mut c_char
where
    F: FnOnce(Value) -> Result<Value, String>,
{
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req = read_input(request_json)?;
        let data = f(req)?;
        Ok::<String, String>(json!({ "ok": true, "data": data }).to_string())
    }));
    match result {
        Ok(Ok(payload)) => into_c_string(&payload),
        Ok(Err(err)) => error_json(&err),
        Err(_) => error_json("panic intercepted at C-ABI boundary"),
    }
}

/// `#159` — CineFocus Real-Time Depth-of-Field Rack Focus & 12-Tap Vogel Bokeh Evaluator.
///
/// # Safety
/// `request_json` must be null or a valid, NUL-terminated C string for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_cine_focus_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        validate_cine_focus_wgsl().map_err(|e| e.to_string())?;
        let width = 32_u32;
        let height = 32_u32;
        let focus_depth = req
            .get("focus_depth")
            .or_else(|| req.get("focus_distance"))
            .and_then(Value::as_f64)
            .unwrap_or(0.35) as f32;
        let aperture_fstop = req
            .get("aperture_fstop")
            .or_else(|| req.get("aperture_f_stop"))
            .and_then(Value::as_f64)
            .unwrap_or(2.0) as f32;
        let max_coc_px = req
            .get("max_coc_px")
            .or_else(|| req.get("max_coc_radius_px"))
            .and_then(Value::as_f64)
            .unwrap_or(14.0) as f32;
        if !focus_depth.is_finite() || !aperture_fstop.is_finite() || !max_coc_px.is_finite() {
            return Err("focus_depth, aperture_fstop, and max_coc_px must be finite f32 values".to_string());
        }
        let bypass = req.get("bypass").and_then(Value::as_bool).unwrap_or(false);

        let cfg = CineFocusConfig {
            focus_depth,
            aperture_fstop,
            max_coc_px,
            bypass,
            ..CineFocusConfig::default()
        };
        let mut rgba = vec![0_u8; (width * height * 4) as usize];
        let mut depth = vec![0.0_f32; (width * height) as usize];
        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;
                let is_fg = x < width / 2;
                depth[idx] = if is_fg {
                    focus_depth
                } else {
                    (focus_depth + 0.45).min(1.0)
                };
                let o = idx * 4;
                rgba[o] = if is_fg { 220 } else { ((x * 29 + y * 13) % 255) as u8 };
                rgba[o + 1] = if is_fg { 180 } else { 90 };
                rgba[o + 2] = if is_fg { 140 } else { 210 };
                rgba[o + 3] = 255;
            }
        }
        let mut state = CineFocusState::new();
        let (_out_rgba, report) =
            apply_cine_focus_rgba8(&rgba, &depth, None, width, height, &cfg, &mut state)
                .map_err(|e| e.to_string())?;
        Ok(json!({
            "wgsl_validated": true,
            "model_id": "video-depth-anything-small-int8",
            "license_spdx": "Apache-2.0",
            "focus_depth": focus_depth,
            "aperture_fstop": aperture_fstop,
            "max_coc_px": max_coc_px,
            "bypassed_zero_lsb": report.bypassed_zero_lsb,
            "mean_coc_px": report.mean_coc_px,
            "occluded_pixels": report.occluded_pixels,
            "estimated_vram_bytes": report.estimated_vram_bytes
        }))
    })
}

/// `#160` — IntelliSearch Local Hybrid RRF (SigLIP 2 Apache-2.0 + SQLite FTS5) Search Evaluator.
///
/// # Safety
/// `request_json` must be null or a valid, NUL-terminated C string for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_intelli_search_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let query = req
            .get("query")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() <= 1024)
            .ok_or_else(|| "query must be a non-empty string (<= 1024 bytes)".to_owned())?;
        let top_k = req
            .get("top_k")
            .and_then(Value::as_u64)
            .unwrap_or(5)
            .clamp(1, 50) as usize;
        let include_dry_run_patch = req
            .get("include_dry_run_patch")
            .and_then(Value::as_bool)
            .unwrap_or(true);

        // Exercise live Schema v3 SQLite FTS5 + Hybrid RRF store in-memory alongside MCP tool.
        let mut store = ProjectStore::open_in_memory().map_err(|e| e.to_string())?;
        store
            .save_project(&ProjectRecord {
                id: "studio_session".to_owned(),
                name: "Studio Session".to_owned(),
                timeline_payload: json!({ "clips": [] }),
                updated_at_epoch_ms: 1_760_000_000_000,
            })
            .map_err(|e| e.to_string())?;
        store
            .upsert_transcript_segment(&TranscriptSegmentRecord {
                project_id: "studio_session".to_owned(),
                media_id: "clip_golden_hour".to_owned(),
                start_ms: 14_200,
                end_ms: 18_200,
                speaker_label: Some("host".to_owned()),
                language_tag: "en".to_owned(),
                text_content: "golden hour sunset beach ocean waves silhouette".to_owned(),
                updated_at_epoch_ms: 1_760_000_000_000,
            })
            .map_err(|e| e.to_string())?;
        let rrf_cfg = HybridRrfConfig {
            top_k,
            ..HybridRrfConfig::default()
        };
        let (sqlite_hits, scanned_rows) = store
            .search_media_hybrid_rrf(
                "studio_session",
                "siglip2-base-patch16-int8",
                Some(query),
                None,
                &rrf_cfg,
            )
            .map_err(|e| e.to_string())?;

        let mcp_req = parse_semantic_search_request(&json!({
            "project_id": "studio_session",
            "query": query,
            "top_k": top_k,
            "mode": req.get("mode").and_then(Value::as_str).unwrap_or("hybrid"),
            "include_dry_run_patch": include_dry_run_patch,
            "target_track_id": "v2_broll",
            "insert_at_frame": 120
        }))?;
        let sample_state = json!({
            "media_index": [
                {
                    "media_id": "clip_golden_hour",
                    "scene_cut_index": 0,
                    "timestamp_ms": 14_200,
                    "duration_ms": 4_000,
                    "visual_tags": "golden hour sunset beach ocean waves silhouette",
                    "transcript": "golden hour sunset beach ocean waves silhouette"
                },
                {
                    "media_id": "clip_podcast_mic",
                    "scene_cut_index": 1,
                    "timestamp_ms": 3_000,
                    "duration_ms": 3_500,
                    "visual_tags": "podcast studio condenser microphone neon rim light",
                    "transcript": "welcome back to the creator studio audio check"
                }
            ]
        });
        let mcp_out = execute_semantic_search(&mcp_req, &sample_state);
        let catalog_count = commercial_safe_multimodal_models().len();

        Ok(json!({
            "schema_version": 3,
            "model_id": "siglip2-base-patch16-int8",
            "license_spdx": "Apache-2.0",
            "commercial_models_registered": catalog_count,
            "sqlite_hybrid_rrf_hits": sqlite_hits.len(),
            "sqlite_scanned_rows": scanned_rows,
            "mcp_search": mcp_out
        }))
    })
}

/// `#161` — Prompt-to-Mask Interactive Segmentation & Bidirectional Optical-Flow Propagation.
///
/// # Safety
/// `request_json` must be null or a valid, NUL-terminated C string for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_prompt_to_mask_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let px = req.get("point_x_norm").and_then(Value::as_f64).unwrap_or(0.5) as f32;
        let py = req.get("point_y_norm").and_then(Value::as_f64).unwrap_or(0.5) as f32;
        if !px.is_finite() || !py.is_finite() {
            return Err("point_x_norm and point_y_norm must be finite f32 values".to_string());
        }
        let frames_count = req
            .get("frames")
            .and_then(Value::as_u64)
            .unwrap_or(3)
            .clamp(1, 8) as usize;
        let width = 32_u32;
        let height = 32_u32;

        let prompts = MaskPromptSet {
            points: vec![
                PromptPoint {
                    x_norm: px,
                    y_norm: py,
                    label: PromptPointLabel::Foreground,
                },
                PromptPoint {
                    x_norm: 0.05,
                    y_norm: 0.05,
                    label: PromptPointLabel::Background,
                },
            ],
            boxes: vec![PromptBox {
                x_norm: 0.25,
                y_norm: 0.25,
                width_norm: 0.5,
                height_norm: 0.5,
            }],
        };

        let mut frames = Vec::with_capacity(frames_count);
        for f in 0..frames_count {
            let mut rgba = vec![0_u8; (width * height * 4) as usize];
            let shift = (f as u32) * 2;
            for y in 0..height {
                for x in 0..width {
                    let inside = x >= 8 + shift && x < 24 + shift && (8..24).contains(&y);
                    let o = ((y * width + x) * 4) as usize;
                    rgba[o] = if inside { 235 } else { 20 };
                    rgba[o + 1] = if inside { 50 } else { 30 };
                    rgba[o + 2] = if inside { 40 } else { 45 };
                    rgba[o + 3] = 255;
                }
            }
            frames.push(rgba);
        }
        let refs: Vec<&[u8]> = frames.iter().map(Vec::as_slice).collect();
        let decoder = BilateralPromptDecoder;
        let mut cache = AlphaStripMemoryCache::with_capacity(32);
        let media_sha = [0x42_u8; 32];
        let report = propagate_prompt_masks(
            &media_sha,
            &refs,
            width,
            height,
            &prompts,
            &PromptMaskConfig::default(),
            &PropagationConfig::default(),
            &decoder,
            &mut cache,
        )
        .map_err(|e| e.to_string())?;

        Ok(json!({
            "model_id": "sam2.1-hiera-tiny-int8",
            "license_spdx": "Apache-2.0",
            "frames_propagated": report.frames.len(),
            "reinvocation_count": report.reinvocation_count,
            "cache_hits": report.cache_hits,
            "first_frame_sha256_prefix": report
                .frames
                .first()
                .map(|f| format!("{:02x}{:02x}{:02x}{:02x}", f.strip.key_sha256[0], f.strip.key_sha256[1], f.strip.key_sha256[2], f.strip.key_sha256[3]))
                .unwrap_or_default()
        }))
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use crate::ffi_abi::capstudio_string_free;

    use super::*;

    fn call_and_parse(f: unsafe extern "C" fn(*const c_char) -> *mut c_char, payload: &str) -> Value {
        let cstr = CString::new(payload).expect("valid cstr");
        let ptr = unsafe { f(cstr.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: `ptr` was allocated by `into_c_string` in `f` and is freed below.
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("utf8")
            .to_owned();
        // SAFETY: `ptr` was returned by a CapStudio C-ABI call above and has not been freed.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid json")
    }

    #[test]
    fn nextgen_vision_ffi_symbols_159_to_161_succeed_and_fail_closed() {
        let r1 = call_and_parse(
            capstudio_cine_focus_json,
            r#"{"focus_depth":0.3,"aperture_fstop":1.8,"max_coc_px":14.0}"#,
        );
        assert_eq!(r1["ok"], true);
        assert_eq!(r1["data"]["wgsl_validated"], true);

        let r2 = call_and_parse(
            capstudio_intelli_search_json,
            r#"{"query":"sunset beach","top_k":5,"include_dry_run_patch":true}"#,
        );
        assert_eq!(r2["ok"], true);
        assert_eq!(r2["data"]["schema_version"], 3);
        assert_eq!(r2["data"]["sqlite_hybrid_rrf_hits"], 1);

        let r3 = call_and_parse(
            capstudio_prompt_to_mask_json,
            r#"{"point_x_norm":0.5,"point_y_norm":0.5,"frames":3}"#,
        );
        assert_eq!(r3["ok"], true);
        assert_eq!(r3["data"]["frames_propagated"], 3);

        // Null pointer fails closed.
        // SAFETY: Passing a null pointer tests the explicit fail-closed null guard.
        let null_ptr = unsafe { capstudio_cine_focus_json(std::ptr::null()) };
        // SAFETY: `null_ptr` is an error JSON CString returned by `error_json`.
        let err_text = unsafe { CStr::from_ptr(null_ptr) }.to_str().expect("utf8").to_owned();
        // SAFETY: `null_ptr` was returned by `error_json` above and has not been freed.
        unsafe { capstudio_string_free(null_ptr) };
        let parsed: Value = serde_json::from_str(&err_text).expect("json");
        assert_eq!(parsed["ok"], false);
    }
}
