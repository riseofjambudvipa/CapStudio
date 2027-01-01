// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI export for Milestone 16.2b (`capstudio_stem_mixer_probe_json`).
//!
//! Bridges `capstudio_audio::mossformer_stem_mixer` (`PermissiveAudioModelRegistry`,
//! Zero-GPL/CC-BY-NC weights firewall, and `LufsLockedStemMixer`) to Flutter's
//! `DenoiseDepthPanel`.

use std::f32::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::{
    AudioModelDescriptor, LufsLockedStemMixer, NeuralAudioModelKind, PermissiveAudioModelRegistry,
    StemMixConfig,
};
use serde::Deserialize;
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_STEM_SAMPLES: usize = 48_000;
const DEFAULT_PROBE_SAMPLES: usize = 240;
const DEFAULT_SAMPLE_RATE_HZ: u32 = 48_000;
const DEFAULT_RAM_CAP_MIB: u32 = 128;

#[derive(Debug, Deserialize)]
struct CustomAudioModelInput {
    #[serde(default = "default_model_kind")]
    kind: NeuralAudioModelKind,
    model_id: String,
    spdx_license: String,
    sha256_hex: String,
    estimated_ram_mib: u32,
    sample_rate_hz: u32,
}

const fn default_model_kind() -> NeuralAudioModelKind {
    NeuralAudioModelKind::MossFormer2Se48k
}

#[derive(Debug, Deserialize)]
struct StemMixerProbeRequest {
    #[serde(default = "default_model_id")]
    model_id: String,
    #[serde(default = "default_ram_cap_mib")]
    sequential_ram_cap_mib: u32,
    #[serde(default = "default_sample_rate_hz")]
    sample_rate_hz: u32,
    #[serde(default = "default_dry_wet_mix")]
    dry_wet_mix: f32,
    #[serde(default)]
    voice_gain_db: f32,
    #[serde(default = "default_music_gain_db")]
    music_gain_db: f32,
    #[serde(default = "default_target_lufs")]
    target_lufs: f32,
    #[serde(default = "default_ceiling_dbfs")]
    ceiling_dbfs: f32,
    #[serde(default)]
    dry_speech: Option<Vec<f32>>,
    #[serde(default)]
    wet_speech: Option<Vec<f32>>,
    #[serde(default)]
    music_stem: Option<Vec<f32>>,
    #[serde(default)]
    include_mixed_samples: bool,
    #[serde(default)]
    validate_custom_model: Option<CustomAudioModelInput>,
}

fn default_model_id() -> String {
    NeuralAudioModelKind::MossFormer2Se48k.canonical_id().to_string()
}

const fn default_ram_cap_mib() -> u32 {
    DEFAULT_RAM_CAP_MIB
}

const fn default_sample_rate_hz() -> u32 {
    DEFAULT_SAMPLE_RATE_HZ
}

const fn default_dry_wet_mix() -> f32 {
    0.85
}

const fn default_music_gain_db() -> f32 {
    -14.0
}

const fn default_target_lufs() -> f32 {
    -14.0
}

const fn default_ceiling_dbfs() -> f32 {
    -1.0
}

fn parse_c_json<T: for<'de> Deserialize<'de>>(
    ptr: *const c_char,
    label: &str,
) -> Result<T, String> {
    if ptr.is_null() {
        return Err(format!("{label} pointer must not be null"));
    }
    // SAFETY: Caller passed a non-null NUL-terminated C string for this call.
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

fn synthesize_probe_stems(sample_rate_hz: u32) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let sr = sample_rate_hz as f32;
    let mut dry = Vec::with_capacity(DEFAULT_PROBE_SAMPLES);
    let mut wet = Vec::with_capacity(DEFAULT_PROBE_SAMPLES);
    let mut music = Vec::with_capacity(DEFAULT_PROBE_SAMPLES);
    for i in 0..DEFAULT_PROBE_SAMPLES {
        let t = i as f32 / sr;
        let voice_clean = 0.24 * (TAU * 220.0 * t).sin() + 0.08 * (TAU * 660.0 * t).sin();
        let room_reverb = 0.06 * (TAU * 135.0 * t + 0.4).sin();
        let bgm = 0.14 * (TAU * 110.0 * t).sin();
        dry.push(voice_clean + room_reverb);
        wet.push(voice_clean);
        music.push(bgm);
    }
    (dry, wet, music)
}

struct ResolvedStems {
    dry: Vec<f32>,
    wet: Vec<f32>,
    music: Vec<f32>,
    used_synthetic_probe: bool,
}

fn resolve_stem_buffers(
    dry: Option<Vec<f32>>,
    wet: Option<Vec<f32>>,
    music: Option<Vec<f32>>,
    sample_rate_hz: u32,
) -> Result<ResolvedStems, String> {
    match (dry, wet, music) {
        (None, None, None) => {
            let (d, w, m) = synthesize_probe_stems(sample_rate_hz);
            Ok(ResolvedStems { dry: d, wet: w, music: m, used_synthetic_probe: true })
        }
        (Some(d), Some(w), Some(m)) => {
            if d.len() > MAX_STEM_SAMPLES
                || w.len() > MAX_STEM_SAMPLES
                || m.len() > MAX_STEM_SAMPLES
            {
                return Err(format!(
                    "stem buffer length exceeds FFI ceiling {MAX_STEM_SAMPLES} samples"
                ));
            }
            Ok(ResolvedStems { dry: d, wet: w, music: m, used_synthetic_probe: false })
        }
        _ => Err("provide either all three of dry_speech, wet_speech, music_stem or omit all three"
            .to_string()),
    }
}

fn descriptor_json(desc: &AudioModelDescriptor) -> serde_json::Value {
    json!({
        "kind": desc.kind,
        "model_id": desc.model_id,
        "spdx_license": desc.spdx_license,
        "sha256_hex": desc.sha256_hex,
        "estimated_ram_mib": desc.estimated_ram_mib,
        "sample_rate_hz": desc.sample_rate_hz,
    })
}

fn handle_stem_mixer_probe(req: StemMixerProbeRequest) -> Result<serde_json::Value, String> {
    let mut registry = PermissiveAudioModelRegistry::new(req.sequential_ram_cap_mib)
        .map_err(|e| e.to_string())?;
    for builtin in PermissiveAudioModelRegistry::default_permissive().models() {
        if builtin.estimated_ram_mib <= req.sequential_ram_cap_mib {
            registry.register(builtin.clone()).map_err(|e| e.to_string())?;
        }
    }

    if let Some(custom) = req.validate_custom_model {
        let desc = AudioModelDescriptor {
            kind: custom.kind,
            model_id: custom.model_id,
            spdx_license: custom.spdx_license,
            sha256_hex: custom.sha256_hex,
            estimated_ram_mib: custom.estimated_ram_mib,
            sample_rate_hz: custom.sample_rate_hz,
        };
        registry.register(desc).map_err(|e| e.to_string())?;
    }

    let selected_id = req.model_id.trim();
    if selected_id.is_empty() {
        return Err("model_id must not be empty".to_string());
    }
    let selected_model = registry
        .get_by_id(selected_id)
        .ok_or_else(|| {
            format!(
                "model `{selected_id}` is not registered or exceeds sequential RAM cap {} MiB",
                req.sequential_ram_cap_mib
            )
        })?
        .clone();

    let config = StemMixConfig {
        sample_rate_hz: req.sample_rate_hz,
        dry_wet_mix: req.dry_wet_mix,
        voice_gain_db: req.voice_gain_db,
        music_gain_db: req.music_gain_db,
        target_lufs: req.target_lufs,
        ceiling_dbfs: req.ceiling_dbfs,
    };
    let mixer = LufsLockedStemMixer::new(config).map_err(|e| e.to_string())?;
    let stems =
        resolve_stem_buffers(req.dry_speech, req.wet_speech, req.music_stem, req.sample_rate_hz)?;
    let (mixed, report) = mixer
        .mix_stems(&stems.dry, &stems.wet, &stems.music)
        .map_err(|e| e.to_string())?;
    let used_synthetic_probe = stems.used_synthetic_probe;

    let available_models = registry
        .models()
        .iter()
        .map(descriptor_json)
        .collect::<Vec<_>>();

    let mut payload = json!({
        "ok": true,
        "selected_model": descriptor_json(&selected_model),
        "sequential_ram_cap_mib": registry.sequential_ram_cap_mib(),
        "peak_sequential_ram_mib": registry.peak_sequential_ram_mib(),
        "registered_model_count": registry.models().len(),
        "used_synthetic_probe": used_synthetic_probe,
        "available_models": available_models,
        "config": config,
        "report": report,
    });
    if req.include_mixed_samples {
        payload["mixed_samples"] = json!(mixed);
    }
    Ok(payload)
}

/// Validates MossFormer2 / DeepFilterNet3 / GTCRN models under `PermissiveAudioModelRegistry`
/// (Zero-GPL/CC-BY-NC weights firewall + sequential RAM cap) and executes `LufsLockedStemMixer`
/// dry/wet + voice/music LUFS-locked stem mixing with brickwall peak clamping.
///
/// The caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_stem_mixer_probe_json(request_json: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req =
            parse_c_json::<StemMixerProbeRequest>(request_json, "capstudio_stem_mixer_probe_json")?;
        handle_stem_mixer_probe(req)
    }));
    match result {
        Ok(Ok(val)) => into_c_string(&val.to_string()),
        Ok(Err(msg)) => error_json(&msg),
        Err(_) => error_json("panic inside capstudio_stem_mixer_probe_json"),
    }
}
