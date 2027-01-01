// SPDX-License-Identifier: Apache-2.0

//! Panic-safe C-ABI FFI surface exposing CapStudio Studio Pro engines to `dart:ffi`:
//! 1. Offline broadcast voice enhancer & spectral Wiener denoiser (`capstudio_audio::voice_enhance`)
//! 2. Viral hook-score & retention pacing analyzer (`capstudio_publish::retention_analyzer`)
//! 3. Dual-tier `<128 MiB` NV12/P010 4K60 scrubbing frame-cache bridge (`frame_cache_bridge`)

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::voice_enhance::{
    VoiceEnhanceConfig, VoiceEnhancePreset, enhance_voice_mono,
};
use capstudio_publish::retention_analyzer::{
    CaptionWordTiming, RetentionPlatform, VisualEvent, analyze_retention,
};
use capstudio_render::{FRAME_CACHE_HARD_CAP_BYTES, FrameAdmissionRequest};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::frame_cache_bridge::FrameCacheBridgeSession;
use crate::platform_adapter::TargetPlatform;

/// Hard per-call PCM ceiling (`10` seconds at `48 kHz` mono) to prevent FFI OOM abuse.
const MAX_FFI_VOICE_SAMPLES: usize = 480_000;
/// Hard per-call frame admission cap for stateless FFI frame-cache probes.
const MAX_FFI_FRAME_ADMISSIONS: usize = 64;

fn parse_c_json<T: for<'de> Deserialize<'de>>(
    ptr: *const c_char,
    label: &str,
) -> Result<T, String> {
    if ptr.is_null() {
        return Err(format!("{label} pointer must not be null"));
    }
    // SAFETY: Caller passed a non-null NUL-terminated C string for the duration of this call.
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    if bytes.len() > crate::ffi_abi::MAX_FFI_PAYLOAD_BYTES {
        return Err(format!("{label} exceeds FFI payload size limit"));
    }
    let raw = std::str::from_utf8(bytes)
        .map_err(|_| format!("{label} must be valid UTF-8"))?;
    if raw.trim().is_empty() {
        return Err(format!("{label} must not be empty"));
    }
    serde_json::from_str::<T>(raw).map_err(|e| format!("invalid {label} JSON: {e}"))
}

#[derive(Debug, Deserialize)]
struct VoiceEnhanceFfiRequest {
    #[serde(default)]
    preset: Option<VoiceEnhancePreset>,
    #[serde(default)]
    sample_rate_hz: Option<u32>,
    #[serde(default)]
    config: Option<VoiceEnhanceConfig>,
    samples: Vec<f32>,
    #[serde(default)]
    include_output_samples: bool,
}

#[derive(Debug, Deserialize)]
struct RetentionAnalyzeFfiRequest {
    duration_ms: u64,
    platform: RetentionPlatform,
    #[serde(default)]
    words: Vec<CaptionWordTiming>,
    #[serde(default)]
    events: Vec<VisualEvent>,
}

const fn default_submission_id() -> u64 {
    1
}

#[derive(Debug, Deserialize)]
struct FrameCacheProbeFfiRequest {
    platform: TargetPlatform,
    velocity_x: f32,
    playhead_frame: i64,
    clip_id: String,
    pts_num: i64,
    pts_den: i64,
    #[serde(default = "default_submission_id")]
    submission_id: u64,
    #[serde(default)]
    admissions: Vec<FrameAdmissionRequest>,
    #[serde(default)]
    simulate_surface_pause: bool,
}

/// Runs the offline broadcast voice enhancer + spectral Wiener denoiser on mono `f32` PCM
/// and returns a JSON report (`input_rms_db`, `output_rms_db`, `estimated_snr_gain_db`,
/// `peak_dbfs`, `samples_processed`, and optional `output_samples`).
///
/// The caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `spec_json` must be null or point to a valid NUL-terminated UTF-8 JSON string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_enhance_voice_preview_json(
    spec_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req: VoiceEnhanceFfiRequest = match parse_c_json(spec_json, "voice_enhance_spec") {
            Ok(v) => v,
            Err(msg) => return error_json(&msg),
        };
        if req.samples.len() > MAX_FFI_VOICE_SAMPLES {
            return error_json(&format!(
                "samples length {} exceeds FFI ceiling {MAX_FFI_VOICE_SAMPLES}",
                req.samples.len()
            ));
        }
        let cfg = match req.config {
            Some(explicit) => explicit,
            None => VoiceEnhanceConfig::from_preset(
                req.preset.unwrap_or(VoiceEnhancePreset::PodcastWarm),
                req.sample_rate_hz.unwrap_or(48_000),
            ),
        };
        match enhance_voice_mono(&req.samples, &cfg) {
            Ok((enhanced, report)) => {
                let brickwall_safe = enhanced
                    .iter()
                    .all(|&s| s.is_finite() && (-1.0..=1.0).contains(&s));
                let payload = if req.include_output_samples {
                    json!({
                        "ok": true,
                        "config": cfg,
                        "report": report,
                        "brickwall_safe": brickwall_safe,
                        "output_samples": enhanced,
                    })
                } else {
                    json!({
                        "ok": true,
                        "config": cfg,
                        "report": report,
                        "brickwall_safe": brickwall_safe,
                    })
                };
                into_c_string(&payload.to_string())
            }
            Err(err) => error_json(&format!("voice_enhance failed: {err}")),
        }
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_enhance_voice_preview_json"))
}

/// Runs the viral 3-second hook-score & retention pacing analyzer on word-level captions
/// and visual pattern-interrupt events, returning deterministic scores and non-overlapping
/// `PacingSuggestion` fixes.
///
/// The caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `spec_json` must be null or point to a valid NUL-terminated UTF-8 JSON string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_analyze_retention_json(
    spec_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req: RetentionAnalyzeFfiRequest =
            match parse_c_json(spec_json, "retention_analyze_spec") {
                Ok(v) => v,
                Err(msg) => return error_json(&msg),
            };
        match analyze_retention(req.duration_ms, req.platform, &req.words, &req.events) {
            Ok(report) => into_c_string(
                &json!({
                    "ok": true,
                    "platform": req.platform,
                    "report": report,
                })
                .to_string(),
            ),
            Err(err) => error_json(&format!("retention_analyze failed: {err}")),
        }
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_analyze_retention_json"))
}

/// Executes a 6-platform dual-tier `<128 MiB` NV12/P010 frame-cache bridge probe: validates
/// platform decode handles, admits frames under the `128 MiB` VRAM ceiling, evaluates
/// bidirectional scrubber velocity, and returns `import_spec`, `outcome`, `cached_frame`,
/// and `stats`.
///
/// The caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `spec_json` must be null or point to a valid NUL-terminated UTF-8 JSON string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_frame_cache_probe_json(
    spec_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req: FrameCacheProbeFfiRequest = match parse_c_json(spec_json, "frame_cache_probe") {
            Ok(v) => v,
            Err(msg) => return error_json(&msg),
        };
        if req.admissions.len() > MAX_FFI_FRAME_ADMISSIONS {
            return error_json(&format!(
                "admissions length {} exceeds FFI ceiling {MAX_FFI_FRAME_ADMISSIONS}",
                req.admissions.len()
            ));
        }

        let mut session = FrameCacheBridgeSession::new(req.platform);
        let import_spec = session.import_spec();
        let mut evicted_count: usize = 0;

        for admission in req.admissions {
            match session.admit_frame(admission, req.playhead_frame) {
                Ok(evicted) => evicted_count = evicted_count.saturating_add(evicted.len()),
                Err(err) => return error_json(&format!("frame_cache admit failed: {err}")),
            }
        }

        if req.simulate_surface_pause {
            let (_gen, drained) = session.on_surface_cleanup_or_pause();
            evicted_count = evicted_count.saturating_add(drained.len());
        }

        match session.scrub_lookup(
            &req.clip_id,
            req.pts_num,
            req.pts_den,
            req.velocity_x,
            req.playhead_frame,
            req.submission_id,
        ) {
            Ok((outcome, cached_frame)) => {
                let stats = session.stats();
                let within_128mib_budget = stats.active_bytes <= FRAME_CACHE_HARD_CAP_BYTES
                    && stats.hard_cap_bytes <= FRAME_CACHE_HARD_CAP_BYTES;
                into_c_string(
                    &json!({
                        "ok": true,
                        "import_spec": import_spec,
                        "outcome": outcome,
                        "cached_frame": cached_frame,
                        "stats": stats,
                        "evicted_count": evicted_count,
                        "within_128mib_budget": within_128mib_budget,
                    })
                    .to_string(),
                )
            }
            Err(err) => error_json(&format!("frame_cache scrub_lookup failed: {err}")),
        }
    }));
    result.unwrap_or_else(|_| error_json("panic in capstudio_frame_cache_probe_json"))
}
