// SPDX-License-Identifier: Apache-2.0

//! Milestone 39.5 — Panic-safe C-ABI FFI exports (`#151–#154`) for Rolling-Shutter
//! Rectification + Film Halation/Optics, Podcast Multicam Auto-Director + Cohen-Massaro
//! Lip-Sync Viseme Timeline, STFT Spectral Voice Mastering, and C2PA Edit-Lineage +
//! Wasm WIT ABI + 2026 Platform/ABR Delivery Validation.

use std::f32::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::{SpectralVoiceMasterConfig, process_spectral_voice_master};
use capstudio_autopilot::{PodcastCamConfig, SpeakerEnergyFrame, plan_podcast_multicam};
use capstudio_c2pa::{C2PA_JUMBF_SUPERBOX_UUID, C2paManifestNode, verify_c2pa_edit_lineage};
use capstudio_code2video::{
    build_lipsync_timeline, sample_lipsync_at, text_to_grapheme_cues,
};
use capstudio_plugin_wasm::{
    WitAbiVersion, audit_zero_ambient_authority, negotiate_wit_abi,
    validate_checked_pcm_buffer, validate_checked_rgba_buffer,
};
use capstudio_publish::{
    AbrLadderRung, CicpColorTag, DeliveryAuditInput, DeliveryPlatform2026, audit_delivery_2026,
};
use capstudio_shaders::{
    FilmHalationOpticsConfig, apply_film_halation_optics_rgba8, validate_film_halation_optics_wgsl,
};
use capstudio_vfx::{
    AffineTransform2D, RollingShutterConfig, rectify_rolling_shutter_scanlines,
    warp_rgba8_with_bypass,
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

/// `#151` — Rolling-Shutter Scanline Rectification, Adaptive Crop Margin & Film Halation/Optics.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_rolling_shutter_halation_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let bypass = req.get("bypass").and_then(Value::as_bool).unwrap_or(false);
        let width = 32u32;
        let height = 32u32;
        let skews: Vec<f64> = (0..16).map(|i| (i as f64 - 7.5) * 0.4).collect();
        let transforms = vec![AffineTransform2D {
            dx: 2.0,
            dy: -1.0,
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
        }];
        let rs_cfg = RollingShutterConfig {
            bypass,
            ..RollingShutterConfig::default()
        };
        let rs = rectify_rolling_shutter_scanlines(width, height, &skews, &transforms, &rs_cfg)
            .map_err(|e| e.to_string())?;

        let src: Vec<u8> = (0..(width * height) as usize)
            .flat_map(|i| {
                let x = (i % width as usize) as u8;
                let y = (i / width as usize) as u8;
                let hi = if (12..20).contains(&x) && (12..20).contains(&y) {
                    250u8
                } else {
                    40u8
                };
                [hi, hi.saturating_sub(15), 32u8, 255u8]
            })
            .collect();
        let warped = warp_rgba8_with_bypass(&src, width, height, 2.5, bypass)
            .map_err(|e| e.to_string())?;

        validate_film_halation_optics_wgsl().map_err(|e| e.to_string())?;
        let optics_cfg = FilmHalationOpticsConfig {
            k1: if bypass { 0.0 } else { -0.05 },
            ca_strength: if bypass { 0.0 } else { 0.01 },
            halation_strength: if bypass { 0.0 } else { 0.45 },
            grain_amp: if bypass { 0.0 } else { 0.02 },
            frame_seed: 39,
            bypass,
            ..FilmHalationOpticsConfig::default()
        };
        let graded = apply_film_halation_optics_rgba8(&warped, width, height, &optics_cfg)
            .map_err(|e| e.to_string())?;

        let bit_exact_bypass = bypass && graded == src;

        Ok(json!({
            "block_count": rs.block_skews_px.len(),
            "max_residual_tilt_px": rs.max_residual_tilt_px,
            "applied_zoom": rs.crop_solution.applied_zoom,
            "requires_border_inpaint": rs.crop_solution.requires_border_inpaint,
            "wgsl_valid": true,
            "output_byte_len": graded.len(),
            "bypassed": rs.bypassed,
            "bit_exact_bypass": bit_exact_bypass,
        }))
    })
}

/// `#152` — Podcast Multicam Auto-Director & Cohen-Massaro Lip-Sync Viseme Timeline.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_podcast_multicam_lipsync_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let phrase = req
            .get("phrase")
            .and_then(Value::as_str)
            .unwrap_or("hello capstudio");
        if phrase.len() > capstudio_code2video::lipsync_viseme::MAX_GRAPHEME_INPUT_BYTES {
            return Err("phrase exceeds 4096-byte lip-sync limit".to_string());
        }
        let enabled = req.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let cfg = PodcastCamConfig {
            enabled,
            frame_step_ms: 50,
            attack_ms: 100,
            hangover_ms: 150,
            overlap_to_wide_ms: 200,
            single_exit_wide_ms: 200,
            min_shot_duration_ms: 500,
            backchannel_ignore_ms: 200,
            j_cut_lead_ms: 150,
            ..PodcastCamConfig::default()
        };
        let mut frames = Vec::with_capacity(60);
        for i in 0..60u64 {
            let t = i * 50;
            let spk = if i < 20 {
                vec![-18.0_f32, -65.0]
            } else if i < 32 {
                vec![-20.0_f32, -21.0]
            } else {
                vec![-65.0_f32, -16.0]
            };
            frames.push(SpeakerEnergyFrame {
                time_ms: t,
                speaker_db: spk,
            });
        }
        let plan = plan_podcast_multicam(&frames, &cfg).map_err(|e| e.to_string())?;

        let cues = text_to_grapheme_cues(phrase, 1_200);
        let timeline = build_lipsync_timeline(&cues, 40).map_err(|e| e.to_string())?;
        let sample = sample_lipsync_at(&timeline, 400);
        let weight_sum: f32 = sample.weights.iter().sum();

        Ok(json!({
            "speaker_count": plan.speaker_count,
            "segment_count": plan.segments.len(),
            "switch_count": plan.switch_count,
            "wide_shot_count": plan.wide_shot_count,
            "bypassed": plan.bypassed,
            "cue_count": cues.len(),
            "dominant_viseme": format!("{:?}", sample.dominant_viseme),
            "blair_shape": format!("{:?}", sample.blair_shape),
            "jaw_open_0_to_1": sample.jaw_open_0_to_1,
            "weight_sum": weight_sum,
        }))
    })
}

/// `#153` — Pure-Rust STFT Spectral Voice Mastering (Dereverb + Split-Band De-Esser + Plosive).
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_spectral_voice_master_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let bypass = req.get("bypass").and_then(Value::as_bool).unwrap_or(false);
        let sr = 48_000u32;
        let len = 4_096usize;
        let input: Vec<f32> = (0..len)
            .map(|i| {
                let t = i as f32 / sr as f32;
                let voice = (TAU * 440.0 * t).sin() * 0.12;
                let sib = (TAU * 7_500.0 * t).sin() * 0.25;
                let plosive = if i < 600 { (TAU * 70.0 * t).sin() * 0.35 } else { 0.0 };
                voice + sib + plosive
            })
            .collect();
        let cfg = SpectralVoiceMasterConfig {
            sample_rate_hz: sr,
            bypass,
            ..SpectralVoiceMasterConfig::default()
        };
        let report = process_spectral_voice_master(&input, &cfg).map_err(|e| e.to_string())?;
        let bit_exact_bypass = bypass && report.processed_samples == input;

        Ok(json!({
            "sample_count": report.processed_samples.len(),
            "latency_samples": report.latency_samples,
            "dereverb_avg_gain_db": report.dereverb_avg_gain_db,
            "deesser_peak_reduction_db": report.deesser_peak_reduction_db,
            "plosive_peak_reduction_db": report.plosive_peak_reduction_db,
            "bypassed": report.bypassed,
            "bit_exact_bypass": bit_exact_bypass,
        }))
    })
}

/// `#154` — C2PA JUMBF Edit-Lineage Verification, Wasm WIT ABI Audit & 2026 ABR Delivery QC.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_c2pa_wit_abr_delivery_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let tamper_hash = req
            .get("tamper_hash")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let root = C2paManifestNode {
            instance_id: "urn:uuid:m39-root".to_owned(),
            label: "c2pa".to_owned(),
            jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
            first_action: "c2pa.created".to_owned(),
            ingredient_ids: Vec::new(),
            assertions: vec!["c2pa.hash.bmff.v3".to_owned(), "c2pa.actions.v2".to_owned()],
            payload_sha256_hex: "a".repeat(64),
            expected_sha256_hex: "a".repeat(64),
            parent_instance_id: None,
            trust_anchor_verified: true,
        };
        let edit = C2paManifestNode {
            instance_id: "urn:uuid:m39-edit".to_owned(),
            label: "c2pa".to_owned(),
            jumbf_uuid: C2PA_JUMBF_SUPERBOX_UUID,
            first_action: "c2pa.opened".to_owned(),
            ingredient_ids: vec!["urn:uuid:m39-root".to_owned()],
            assertions: vec!["c2pa.hash.bmff.v3".to_owned()],
            payload_sha256_hex: if tamper_hash {
                format!("f{}", "b".repeat(63))
            } else {
                "b".repeat(64)
            },
            expected_sha256_hex: "b".repeat(64),
            parent_instance_id: Some("urn:uuid:m39-root".to_owned()),
            trust_anchor_verified: true,
        };
        let lineage = verify_c2pa_edit_lineage(&[root, edit]).map_err(|e| e.to_string())?;

        let wit_compatible = negotiate_wit_abi(
            WitAbiVersion { major: 1, minor: 3, patch: 0 },
            WitAbiVersion { major: 1, minor: 2, patch: 0 },
        )
        .map_err(|e| e.to_string())?;
        let wit_audit = audit_zero_ambient_authority(&["capstudio:host/metrics"]);
        let rgba_bytes = validate_checked_rgba_buffer(16, 16, 4, 1_024, 4_096)
            .map_err(|e| e.to_string())?;
        let pcm_bytes = validate_checked_pcm_buffer(2, 256, 512, 4_096)
            .map_err(|e| e.to_string())?;

        let delivery = audit_delivery_2026(&DeliveryAuditInput {
            platform: DeliveryPlatform2026::YouTube4kHdr,
            codec: "hevc".to_owned(),
            container_moov_first: true,
            has_edit_lists: false,
            file_size_bytes: 120 * 1024 * 1024,
            cicp: CicpColorTag {
                primaries: 9,
                transfer: 16,
                matrix: 9,
                bit_depth: 10,
                full_range: false,
            },
            integrated_lufs: -14.0,
            true_peak_dbtp: -1.5,
            ladder: vec![AbrLadderRung {
                width: 3840,
                height: 2160,
                fps: 60.0,
                declared_avg_bps: 20_000_000,
                measured_avg_bps: 20_400_000,
                measured_peak_bps: 32_000_000,
                keyframe_interval_sec: 2.0,
                segment_duration_sec: 2.0,
            }],
        })
        .map_err(|e| e.to_string())?;

        Ok(json!({
            "lineage_valid": lineage.valid,
            "lineage_trusted": lineage.trusted,
            "hard_binding_ok": lineage.hard_binding_ok,
            "lineage_depth": lineage.lineage_depth,
            "wit_compatible": wit_compatible,
            "wit_zero_ambient_allowed": wit_audit.allowed,
            "rgba_bytes": rgba_bytes,
            "pcm_bytes": pcm_bytes,
            "delivery_passed": delivery.passed,
            "delivery_violations": delivery.violations.len(),
        }))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    use crate::ffi_abi::capstudio_string_free;

    fn call_json(
        func: extern "C" fn(*const c_char) -> *mut c_char,
        payload: &str,
    ) -> Value {
        let cstr = CString::new(payload).expect("valid cstr");
        let raw = func(cstr.as_ptr());
        assert!(!raw.is_null());
        // SAFETY: `raw` was returned by `into_c_string`/`error_json` and is freed once below.
        let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
        // SAFETY: `raw` originated from `into_c_string`/`error_json`.
        unsafe { capstudio_string_free(raw) };
        serde_json::from_str(&text).expect("valid json")
    }

    #[test]
    fn m39_symbols_151_to_154_positive_and_bypass_cases() {
        let r151 = call_json(capstudio_rolling_shutter_halation_json, "{}");
        assert_eq!(r151["ok"], true);
        assert_eq!(r151["data"]["wgsl_valid"], true);
        assert_eq!(r151["data"]["bit_exact_bypass"], false);

        let r151_bp = call_json(capstudio_rolling_shutter_halation_json, r#"{"bypass":true}"#);
        assert_eq!(r151_bp["ok"], true);
        assert_eq!(r151_bp["data"]["bypassed"], true);
        assert_eq!(r151_bp["data"]["bit_exact_bypass"], true);

        let r152 = call_json(
            capstudio_podcast_multicam_lipsync_json,
            r#"{"phrase":"hello world"}"#,
        );
        assert_eq!(r152["ok"], true);
        assert_eq!(r152["data"]["speaker_count"], 2);
        assert_eq!(r152["data"]["bypassed"], false);

        let r153 = call_json(capstudio_spectral_voice_master_json, "{}");
        assert_eq!(r153["ok"], true);
        assert_eq!(r153["data"]["bypassed"], false);
        assert!(r153["data"]["sample_count"].as_u64().unwrap_or(0) == 4_096);

        let r153_bp = call_json(capstudio_spectral_voice_master_json, r#"{"bypass":true}"#);
        assert_eq!(r153_bp["ok"], true);
        assert_eq!(r153_bp["data"]["bit_exact_bypass"], true);

        let r154 = call_json(capstudio_c2pa_wit_abr_delivery_json, "{}");
        assert_eq!(r154["ok"], true);
        assert_eq!(r154["data"]["lineage_valid"], true);
        assert_eq!(r154["data"]["lineage_trusted"], true);
        assert_eq!(r154["data"]["wit_compatible"], true);
        assert_eq!(r154["data"]["delivery_passed"], true);

        let r154_bad = call_json(
            capstudio_c2pa_wit_abr_delivery_json,
            r#"{"tamper_hash":true}"#,
        );
        assert_eq!(r154_bad["ok"], true);
        assert_eq!(r154_bad["data"]["lineage_valid"], false);
        assert_eq!(r154_bad["data"]["hard_binding_ok"], false);
    }

    #[test]
    fn m39_symbols_151_to_154_fail_closed_on_null_and_malformed_json() {
        for func in [
            capstudio_rolling_shutter_halation_json,
            capstudio_podcast_multicam_lipsync_json,
            capstudio_spectral_voice_master_json,
            capstudio_c2pa_wit_abr_delivery_json,
        ] {
            let null_raw = func(std::ptr::null());
            // SAFETY: `null_raw` was returned by `error_json`.
            let null_text = unsafe { CStr::from_ptr(null_raw) }
                .to_str()
                .expect("utf8")
                .to_owned();
            // SAFETY: `null_raw` originated from `error_json`.
            unsafe { capstudio_string_free(null_raw) };
            assert!(null_text.contains(r#""ok":false"#));

            let bad = call_json(func, "{not-json");
            assert_eq!(bad["ok"], false);
        }
    }
}
