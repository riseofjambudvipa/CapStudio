// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI exports for Milestone 18.5 — Pro Pipeline Wiring:
//! - `capstudio_vfx_stabilize_track_json` (`capstudio_vfx::stabilizer`)
//! - `capstudio_c2pa_sign_verify_json` (`capstudio_c2pa`)
//! - `capstudio_interchange_conform_json` (`capstudio_interchange`)
//! - `capstudio_wasm_execute_dry_run_json` (`capstudio_plugin_wasm`)

use std::ffi::c_char;

use capstudio_c2pa::{
    BmffHashAlgorithm, C2paAction, C2paSpecVersion, ContentCredentialsSigner,
    ContentCredentialsVerifier, DigitalSourceType, Ed25519C2paSigner, Ed25519C2paVerifier,
    SigningRequest, embed_c2pa_uuid_box, extract_c2pa_uuid_box, SignedC2paManifest,
};
use capstudio_interchange::{
    ConformClip, export_fcpxml_conform, export_otio_018_conform, import_fcpxml_conform,
    import_otio_018_conform,
};
use capstudio_plugin_wasm::{
    VskillManifest, WasmPluginRuntime, WasmSandboxConfig, compute_wasm_sha256_hex,
};
use capstudio_vfx::stabilizer::{FrameMotionSample, L1StabilizerConfig, L1VideoStabilizer};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_m18_engines::invoke_m18_json_ffi;

const MAX_STABILIZE_SAMPLES: usize = 16_384;
const MAX_BMFF_BYTES: usize = 4 * 1024 * 1024;
const MAX_WASM_BYTES: usize = 1024 * 1024;

#[derive(Debug, Deserialize)]
struct VfxStabilizeRequest {
    #[serde(default)]
    config: L1StabilizerConfig,
    samples: Vec<FrameMotionSample>,
}

#[derive(Debug, Deserialize)]
struct C2paSignVerifyRequest {
    #[serde(default)]
    bmff_bytes: Option<Vec<u8>>,
    #[serde(default)]
    use_sample_mp4: bool,
    #[serde(default = "default_c2pa_seed_hex")]
    signer_seed_hex: String,
    #[serde(default = "default_claim_generator")]
    claim_generator: String,
    #[serde(default = "default_instance_id")]
    instance_id: String,
    #[serde(default = "default_created_at_utc")]
    created_at_utc: String,
    #[serde(default = "default_spec_version")]
    spec_version: String,
    #[serde(default)]
    ai_training_opt_out: bool,
    #[serde(default)]
    tamper_last_byte: bool,
}

fn default_c2pa_seed_hex() -> String {
    "42".repeat(32)
}
fn default_claim_generator() -> String {
    "CapStudio 0.1.0".to_string()
}
fn default_instance_id() -> String {
    "urn:uuid:123e4567-e89b-12d3-a456-426614174000".to_string()
}
fn default_created_at_utc() -> String {
    "2026-12-19T00:00:00Z".to_string()
}
fn default_spec_version() -> String {
    "2.5".to_string()
}

#[derive(Debug, Deserialize)]
struct InterchangeConformRequest {
    #[serde(default = "default_conform_format")]
    format: String,
    #[serde(default = "default_fcpxml_version")]
    fcpxml_version: String,
    #[serde(default)]
    clip: Option<ConformClip>,
    #[serde(default)]
    payload: Option<String>,
    #[serde(default)]
    roundtrip_verify: bool,
}

fn default_conform_format() -> String {
    "otio".to_string()
}
fn default_fcpxml_version() -> String {
    "1.12".to_string()
}

#[derive(Debug, Deserialize)]
struct WasmDryRunRequest {
    manifest: VskillManifest,
    wasm_bytes: Vec<u8>,
    #[serde(default)]
    export_name: Option<String>,
    #[serde(default)]
    args: Vec<i32>,
    #[serde(default)]
    fuel_budget: Option<u64>,
    #[serde(default)]
    max_memory_bytes: Option<usize>,
    #[serde(default)]
    max_table_elements: Option<usize>,
    #[serde(default)]
    max_metric_logs: Option<usize>,
    #[serde(default)]
    auto_fill_sha256: bool,
}

fn build_bmff_box(fourcc: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let len = (8 + payload.len()) as u32;
    let mut out = Vec::with_capacity(len as usize);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(fourcc);
    out.extend_from_slice(payload);
    out
}

fn sample_bmff_mp4() -> Vec<u8> {
    let mut mp4 = Vec::new();
    mp4.extend_from_slice(&build_bmff_box(b"ftyp", b"isom\x00\x00\x02\x00isomiso2mp41"));
    mp4.extend_from_slice(&build_bmff_box(b"moov", b"capstudio-moov-header-v1"));
    mp4.extend_from_slice(&build_bmff_box(b"mdat", b"encoded-av1-frame-payload-0123456789"));
    mp4
}

fn parse_seed32(hex: &str) -> Result<[u8; 32], String> {
    let trimmed = hex.trim();
    if !trimmed.is_ascii() || trimmed.len() != 64 {
        return Err(format!(
            "signer_seed_hex must be exactly 64 hex chars, got {}",
            trimmed.len()
        ));
    }
    let mut out = [0_u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let pair = &trimmed[i * 2..i * 2 + 2];
        *slot = u8::from_str_radix(pair, 16)
            .map_err(|_| format!("invalid hex byte `{pair}` in signer_seed_hex"))?;
    }
    Ok(out)
}

fn handle_vfx_stabilize_track(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("vfx stabilize request JSON must not be empty".to_string());
    }
    let req: VfxStabilizeRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid vfx stabilize JSON: {err}"))?;
    if req.samples.len() > MAX_STABILIZE_SAMPLES {
        return Err(format!(
            "samples count {} exceeds max {MAX_STABILIZE_SAMPLES}",
            req.samples.len()
        ));
    }
    let stabilizer = L1VideoStabilizer::new(req.config).map_err(|err| err.to_string())?;
    let result = stabilizer
        .stabilize(&req.samples)
        .map_err(|err| err.to_string())?;
    Ok(json!({ "ok": true, "data": result }).to_string())
}

fn handle_c2pa_sign_verify(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("c2pa sign/verify request JSON must not be empty".to_string());
    }
    let req: C2paSignVerifyRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid c2pa sign/verify JSON: {err}"))?;
    let seed = parse_seed32(&req.signer_seed_hex)?;
    let spec_version = match req.spec_version.trim() {
        "2.4" => C2paSpecVersion::V2_4,
        "2.5" => C2paSpecVersion::V2_5,
        other => return Err(format!("unsupported C2PA spec_version `{other}` (use 2.4 or 2.5)")),
    };

    let mp4 = if req.use_sample_mp4 {
        sample_bmff_mp4()
    } else {
        let bytes = req
            .bmff_bytes
            .ok_or_else(|| "either bmff_bytes or use_sample_mp4=true is required".to_string())?;
        if bytes.is_empty() || bytes.len() > MAX_BMFF_BYTES {
            return Err(format!(
                "bmff_bytes length {} out of 1..={MAX_BMFF_BYTES}",
                bytes.len()
            ));
        }
        bytes
    };

    let signer = Ed25519C2paSigner::from_seed(seed);
    let sign_req = SigningRequest {
        spec_version,
        claim_generator: req.claim_generator,
        instance_id: req.instance_id,
        created_at_utc: req.created_at_utc,
        actions: vec![C2paAction {
            action: "c2pa.created".to_owned(),
            software_agent: "CapStudio 0.1.0".to_owned(),
            digital_source_type: DigitalSourceType::AlgorithmicMedia,
        }],
        hash_alg: BmffHashAlgorithm::Sha256,
        ai_training_opt_out: req.ai_training_opt_out,
    };

    let manifest = signer.sign_bmff(&mp4, &sign_req).map_err(|e| e.to_string())?;
    let manifest_bytes = serde_json::to_vec(&manifest).map_err(|e| e.to_string())?;
    let mut signed_mp4 = embed_c2pa_uuid_box(&mp4, &manifest_bytes).map_err(|e| e.to_string())?;
    if req.tamper_last_byte
        && let Some(last) = signed_mp4.last_mut()
    {
        *last ^= 0x01;
    }

    let extracted = extract_c2pa_uuid_box(&signed_mp4)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "C2PA uuid box missing after embed".to_string())?;
    let decoded: SignedC2paManifest =
        serde_json::from_slice(&extracted).map_err(|e| e.to_string())?;
    let report = Ed25519C2paVerifier
        .verify_bmff(&signed_mp4, &decoded)
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "data": {
            "verification": report,
            "signed_bmff_bytes": signed_mp4.len(),
            "manifest_bytes": manifest_bytes.len(),
            "signature_alg": manifest.signature_alg,
        }
    })
    .to_string())
}

fn handle_interchange_conform(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("interchange conform request JSON must not be empty".to_string());
    }
    let req: InterchangeConformRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid interchange conform JSON: {err}"))?;
    let format = req.format.trim().to_ascii_lowercase();

    match (format.as_str(), req.clip, req.payload) {
        ("otio", Some(clip), None) => {
            let (exported, export_report) =
                export_otio_018_conform(&clip).map_err(|e| e.to_string())?;
            let roundtrip_clip_name = if req.roundtrip_verify {
                let (parsed, _) =
                    import_otio_018_conform(&exported).map_err(|e| e.to_string())?;
                Some(parsed.name)
            } else {
                None
            };
            Ok(json!({
                "ok": true,
                "data": {
                    "format": "otio",
                    "lossless": export_report.is_lossless(),
                    "diagnostics": export_report.diagnostics,
                    "roundtrip_clip_name": roundtrip_clip_name,
                    "output_bytes": exported.len(),
                    "output": exported,
                }
            })
            .to_string())
        }
        ("otio", None, Some(payload)) => {
            let (clip, report) = import_otio_018_conform(&payload).map_err(|e| e.to_string())?;
            Ok(json!({
                "ok": true,
                "data": {
                    "format": "otio",
                    "lossless": report.is_lossless(),
                    "diagnostics": report.diagnostics,
                    "clip": clip,
                }
            })
            .to_string())
        }
        ("fcpxml", Some(clip), None) => {
            let (exported, export_report) =
                export_fcpxml_conform(&clip, &req.fcpxml_version).map_err(|e| e.to_string())?;
            let roundtrip_clip_name = if req.roundtrip_verify {
                let (parsed, _) = import_fcpxml_conform(&exported).map_err(|e| e.to_string())?;
                Some(parsed.name)
            } else {
                None
            };
            Ok(json!({
                "ok": true,
                "data": {
                    "format": "fcpxml",
                    "fcpxml_version": req.fcpxml_version,
                    "lossless": export_report.is_lossless(),
                    "diagnostics": export_report.diagnostics,
                    "roundtrip_clip_name": roundtrip_clip_name,
                    "output_bytes": exported.len(),
                    "output": exported,
                }
            })
            .to_string())
        }
        ("fcpxml", None, Some(payload)) => {
            let (clip, report) = import_fcpxml_conform(&payload).map_err(|e| e.to_string())?;
            Ok(json!({
                "ok": true,
                "data": {
                    "format": "fcpxml",
                    "lossless": report.is_lossless(),
                    "diagnostics": report.diagnostics,
                    "clip": clip,
                }
            })
            .to_string())
        }
        (other, _, _) if other != "otio" && other != "fcpxml" => Err(format!(
            "unsupported conform format `{other}` (expected `otio` or `fcpxml`)"
        )),
        _ => Err("provide either `clip` (export) or `payload` (import), not both or neither".to_string()),
    }
}

fn handle_wasm_execute_dry_run(request_json: &str) -> Result<String, String> {
    if request_json.trim().is_empty() {
        return Err("wasm dry-run request JSON must not be empty".to_string());
    }
    let mut req: WasmDryRunRequest = serde_json::from_str(request_json)
        .map_err(|err| format!("invalid wasm dry-run JSON: {err}"))?;
    if req.wasm_bytes.is_empty() || req.wasm_bytes.len() > MAX_WASM_BYTES {
        return Err(format!(
            "wasm_bytes length {} out of 1..={MAX_WASM_BYTES}",
            req.wasm_bytes.len()
        ));
    }
    if req.auto_fill_sha256 {
        req.manifest.wasm_sha256 = compute_wasm_sha256_hex(&req.wasm_bytes);
    }

    let defaults = WasmSandboxConfig::default();
    let fuel_budget = req.fuel_budget.unwrap_or(defaults.fuel_budget);
    let max_memory_bytes = req.max_memory_bytes.unwrap_or(defaults.max_memory_bytes);
    let max_table_elements = req.max_table_elements.unwrap_or(defaults.max_table_elements);
    let max_metric_logs = req.max_metric_logs.unwrap_or(defaults.max_metric_logs);
    if fuel_budget == 0 || fuel_budget > defaults.fuel_budget
        || max_memory_bytes == 0 || max_memory_bytes > defaults.max_memory_bytes
        || max_table_elements == 0 || max_table_elements > defaults.max_table_elements
        || max_metric_logs == 0 || max_metric_logs > defaults.max_metric_logs
    {
        return Err("WASM sandbox overrides must be within 1..=default safety caps".to_string());
    }
    let cfg = WasmSandboxConfig {
        fuel_budget,
        max_memory_bytes,
        max_table_elements,
        max_metric_logs,
        ..defaults
    };
    let runtime = WasmPluginRuntime::new(cfg).map_err(|e| e.to_string())?;
    let export_name = req
        .export_name
        .as_deref()
        .unwrap_or(&req.manifest.entry_export);
    let report = runtime
        .execute_export_i32(&req.manifest, &req.wasm_bytes, export_name, &req.args)
        .map_err(|e| e.to_string())?;
    Ok(json!({ "ok": true, "data": report }).to_string())
}

/// Runs pure-Rust L1 optimal camera-path stabilization on inter-frame motion samples.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_vfx_stabilize_track_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_m18_json_ffi(
        "capstudio_vfx_stabilize_track_json",
        request_json,
        handle_vfx_stabilize_track,
    )
}

/// Signs, embeds `c2pa` UUID box, extracts, and verifies an ISO-BMFF container with Ed25519.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_c2pa_sign_verify_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_m18_json_ffi(
        "capstudio_c2pa_sign_verify_json",
        request_json,
        handle_c2pa_sign_verify,
    )
}

/// Exports or imports OTIO 0.18 / FCPXML 1.11-1.13 conform timelines with diagnostics.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_interchange_conform_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_m18_json_ffi(
        "capstudio_interchange_conform_json",
        request_json,
        handle_interchange_conform,
    )
}

/// Validates and executes a `.vskill` WebAssembly module inside the pure-Rust `wasmi` sandbox.
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null (which fails closed).
/// Caller must free the returned string via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_wasm_execute_dry_run_json(
    request_json: *const c_char,
) -> *mut c_char {
    invoke_m18_json_ffi(
        "capstudio_wasm_execute_dry_run_json",
        request_json,
        handle_wasm_execute_dry_run,
    )
}
