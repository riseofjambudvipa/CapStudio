// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI export for Milestone 29.2 — Multi-Roll Director Engine (`#112`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_autopilot::{
    MultiRollRequest, RollPacingPreset, RollScriptBeat, plan_multi_roll,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn d_true() -> bool {
    true
}
fn d_title() -> String {
    "Multi-Roll Creator Edit".to_string()
}
fn d_preset() -> String {
    "viral_short".to_string()
}
fn d_duration_ms() -> u64 {
    14_000
}

#[derive(Deserialize)]
struct MultiRollFfiInput {
    #[serde(default = "d_title")]
    title: String,
    #[serde(default = "d_preset")]
    preset: String,
    #[serde(default = "d_duration_ms")]
    total_duration_ms: u64,
    #[serde(default)]
    cadence_ms: Option<u64>,
    #[serde(default = "d_true")]
    has_talking_head_a_roll: bool,
    #[serde(default = "d_true")]
    enable_jl_cuts: bool,
    #[serde(default = "d_true")]
    enable_s_roll_sfx: bool,
    #[serde(default)]
    beats: Vec<RollScriptBeat>,
}

fn parse_preset(s: &str) -> Result<RollPacingPreset, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "viral_short" | "shorts" | "reels" => Ok(RollPacingPreset::ViralShort),
        "youtube_documentary" | "documentary" => Ok(RollPacingPreset::YouTubeDocumentary),
        "podcast_multi_cam" | "podcast" => Ok(RollPacingPreset::PodcastMultiCam),
        "faceless_explainer" | "faceless" => Ok(RollPacingPreset::FacelessExplainer),
        other => Err(format!("unsupported multi-roll preset: {other}")),
    }
}

fn default_demo_beats(total_duration_ms: u64) -> Vec<RollScriptBeat> {
    let q = (total_duration_ms / 4).max(1_000);
    let b1_end = q.min(total_duration_ms);
    let b2_end = (q * 2).min(total_duration_ms);
    let b3_end = (q * 3).min(total_duration_ms);
    let mut beats = vec![RollScriptBeat {
        start_ms: 0,
        end_ms: b1_end,
        text: "Hook: 3 multi-roll pacing tricks for higher retention".to_string(),
        speaker_id: "host".to_string(),
    }];
    if b2_end > b1_end {
        beats.push(RollScriptBeat {
            start_ms: b1_end,
            end_ms: b2_end,
            text: "Close reaction cutaway on guest perspective".to_string(),
            speaker_id: "guest".to_string(),
        });
    }
    if b3_end > b2_end {
        beats.push(RollScriptBeat {
            start_ms: b2_end,
            end_ms: b3_end,
            text: "Show studio timeline footage with 40% B-Roll coverage".to_string(),
            speaker_id: "host".to_string(),
        });
    }
    if total_duration_ms > b3_end {
        beats.push(RollScriptBeat {
            start_ms: b3_end,
            end_ms: total_duration_ms,
            text: "Step 3: punch in V-Roll stat callouts and S-Roll risers".to_string(),
            speaker_id: "host".to_string(),
        });
    }
    beats
}

fn read_input(raw_json: *const c_char) -> Result<String, String> {
    if raw_json.is_null() {
        return Err("null FFI payload pointer".to_string());
    }
    // SAFETY: Caller supplies a NUL-terminated UTF-8 C string or NULL.
    let bytes = unsafe { CStr::from_ptr(raw_json) }.to_bytes();
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err(format!(
            "FFI payload exceeds {MAX_FFI_PAYLOAD_BYTES} byte limit"
        ));
    }
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|e| format!("invalid UTF-8 FFI payload: {e}"))
}

fn dispatch_multi_roll(raw_json: *const c_char) -> Result<serde_json::Value, String> {
    let text = read_input(raw_json)?;
    let trimmed = if text.trim().is_empty() { "{}" } else { text.as_str() };
    let input: MultiRollFfiInput =
        serde_json::from_str(trimmed).map_err(|e| format!("invalid JSON: {e}"))?;
    let preset = parse_preset(&input.preset)?;
    let beats = if input.beats.is_empty() {
        default_demo_beats(input.total_duration_ms)
    } else {
        input.beats
    };
    let req = MultiRollRequest {
        title: input.title,
        preset,
        total_duration_ms: input.total_duration_ms,
        cadence_ms: input.cadence_ms,
        has_talking_head_a_roll: input.has_talking_head_a_roll,
        enable_jl_cuts: input.enable_jl_cuts,
        enable_s_roll_sfx: input.enable_s_roll_sfx,
        beats,
    };
    let plan = plan_multi_roll(&req).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "schema_version": 1,
        "plan": plan,
    }))
}

/// `#112` Compiles a deterministic Multi-Roll Director Plan (A/B/C/V/S-Roll + J/L-Cuts).
///
/// # Safety
/// `input_json` may be NULL (uses default demo payload) or a valid NUL-terminated UTF-8 string.
/// The returned C string MUST be freed via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_multi_roll_plan_json(input_json: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| dispatch_multi_roll(input_json)));
    match result {
        Ok(Ok(val)) => into_c_string(&val.to_string()),
        Ok(Err(msg)) => error_json(&msg),
        Err(_) => error_json("panic in capstudio_multi_roll_plan_json"),
    }
}
