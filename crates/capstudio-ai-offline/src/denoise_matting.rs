// SPDX-License-Identifier: Apache-2.0

//! Milestone 13.2: Zero-GPL `<50 MiB` neural speech denoiser (`DeepFilterNet3`,
//! `GTCRN`) and `<80 MiB` Apache-2.0 portrait matting (`MediaPipe Selfie`,
//! `MODNet`, `U2-Netp`) ONNX registries with hard-banned non-commercial/GPL
//! model enforcement and temporal EMA matte smoothing.

use std::collections::BTreeMap;

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::sha256_hex;
use crate::stt_diarization::{DeviceTier, MOBILE_RAM_CEILING_MB, SpdxModelLicenseFirewall};

/// Maximum mobile ONNX weight size for neural speech denoisers (`50 MiB`).
pub const DENOISE_MOBILE_ONNX_CAP_MIB: f32 = 50.0;

/// Maximum mobile ONNX weight size for portrait/object matting (`80 MiB`).
pub const MATTING_MOBILE_ONNX_CAP_MIB: f32 = 80.0;

/// Explicitly banned non-commercial (`CC-BY-NC-4.0`) or copyleft (`GPL-3.0`)
/// speech/matting model identifiers rejected fail-closed before registration.
pub const BANNED_DENOISE_MATTING_MODELS: &[&str] = &[
    "bria-rmbg-2.0",
    "rmbg-2.0",
    "rmbg-3.0",
    "robustvideomatting",
    "rvm",
    "rembg-default",
];

/// Task domain for Milestone 13.2 offline ONNX models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnhanceMattingTask {
    /// Offline neural speech enhancement / denoising (`<= 50 MiB` mobile cap).
    SpeechDenoise,
    /// Offline portrait or object alpha matting (`<= 80 MiB` mobile cap).
    PortraitMatting,
}

/// Verified permissive (`MIT` / `Apache-2.0`) neural speech denoiser presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DenoiseOnnxModel {
    /// `DeepFilterNet3` (`MIT OR Apache-2.0`, `8.5 MiB`, 48 kHz studio).
    DeepFilterNet3,
    /// `GTCRN` (`MIT`, `0.6 MiB`, 16 kHz mobile / STT pre-filter).
    GtcrnInt8,
}

/// Verified `Apache-2.0` portrait & object matting presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortraitMattingModel {
    /// `MediaPipe Selfie Segmentation` (`Apache-2.0`, `0.5 MiB`, 60fps preview).
    MediaPipeSelfie,
    /// `MODNet` FP16 (`Apache-2.0`, `13.0 MiB`, hair-strand export matting).
    ModNetFp16,
    /// `U2-Netp` (`Apache-2.0`, `4.6 MiB`, general object cutout).
    U2Netp,
}

/// Descriptor for a registered Milestone 13.2 denoise or matting ONNX model.
#[derive(Debug, Clone, PartialEq)]
pub struct DenoiseMattingDescriptor {
    /// Unique lowercase model identifier.
    pub model_id: String,
    /// Task domain (speech denoise vs. portrait matting).
    pub task: EnhanceMattingTask,
    /// SPDX license expression (must pass `SpdxModelLicenseFirewall`).
    pub license_spdx: String,
    /// Weight size on disk in MiB.
    pub weight_mib: f32,
    /// Estimated peak sequential RAM in MiB.
    pub estimated_ram_mb: u32,
    /// Expected lowercase 64-char SHA-256 hex digest.
    pub sha256_hex: String,
    /// Native sample rate (Hz) for denoisers, or `None` for vision matting.
    pub sample_rate_hz: Option<u32>,
}

/// Validates that a model identifier is not on the banned non-commercial/GPL list.
pub fn validate_denoise_matting_model_id(model_id: &str) -> OfflineAiResult<()> {
    let trimmed = model_id.trim();
    if trimmed.is_empty() {
        return Err(OfflineAiError::InvalidArgument("model_id cannot be empty".to_string()));
    }
    if !trimmed.is_ascii() {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: trimmed.to_string(),
            license: "non-ASCII homoglyph characters rejected".to_string(),
        });
    }
    let lowered = trimmed.to_ascii_lowercase();
    let compact = crate::multimodal_embedding_registry::normalize_model_token(trimmed);
    for banned in BANNED_DENOISE_MATTING_MODELS {
        let banned_compact = crate::multimodal_embedding_registry::normalize_model_token(banned);
        if lowered.contains(banned)
            || (!banned_compact.is_empty() && compact.contains(&banned_compact))
        {
            return Err(OfflineAiError::DisallowedLicense {
                model_id: trimmed.to_string(),
                license: format!("banned non-commercial/GPL model pattern `{banned}`"),
            });
        }
    }
    Ok(())
}

/// Validates a 64-character lowercase hex SHA-256 digest string.
fn validate_sha256_hex(model_id: &str, digest: &str) -> OfflineAiResult<()> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(OfflineAiError::InvalidArgument(format!("invalid sha256_hex for `{model_id}`")));
    }
    Ok(())
}

/// Sequential RAM-bounded ONNX registry for Milestone 13.2 denoise & matting.
#[derive(Debug, Clone)]
pub struct DenoiseMattingRegistry {
    device_tier: DeviceTier,
    models: BTreeMap<String, DenoiseMattingDescriptor>,
    active_model_id: Option<String>,
}

impl DenoiseMattingRegistry {
    /// Creates an empty registry targeting the specified `DeviceTier`.
    #[must_use]
    pub fn new(device_tier: DeviceTier) -> Self {
        Self {
            device_tier,
            models: BTreeMap::new(),
            active_model_id: None,
        }
    }

    /// Registers the 5 verified Milestone 13.2 permissive models
    /// (`DeepFilterNet3`, `GTCRN`, `MediaPipeSelfie`, `ModNetFp16`, `U2Netp`).
    pub fn with_default_permissive_models(device_tier: DeviceTier) -> OfflineAiResult<Self> {
        let mut reg = Self::new(device_tier);
        let defaults = [
            DenoiseMattingDescriptor {
                model_id: "deepfilternet3-48k-onnx".to_string(),
                task: EnhanceMattingTask::SpeechDenoise,
                license_spdx: "MIT".to_string(),
                weight_mib: 8.5,
                estimated_ram_mb: 36,
                sha256_hex: sha256_hex(b"capstudio-m13-deepfilternet3-48k-onnx-v1"),
                sample_rate_hz: Some(48_000),
            },
            DenoiseMattingDescriptor {
                model_id: "gtcrn-16k-int8-onnx".to_string(),
                task: EnhanceMattingTask::SpeechDenoise,
                license_spdx: "MIT".to_string(),
                weight_mib: 0.6,
                estimated_ram_mb: 12,
                sha256_hex: sha256_hex(b"capstudio-m13-gtcrn-16k-int8-onnx-v1"),
                sample_rate_hz: Some(16_000),
            },
            DenoiseMattingDescriptor {
                model_id: "mediapipe-selfie-seg-onnx".to_string(),
                task: EnhanceMattingTask::PortraitMatting,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 0.5,
                estimated_ram_mb: 18,
                sha256_hex: sha256_hex(b"capstudio-m13-mediapipe-selfie-seg-onnx-v1"),
                sample_rate_hz: None,
            },
            DenoiseMattingDescriptor {
                model_id: "modnet-portrait-fp16-onnx".to_string(),
                task: EnhanceMattingTask::PortraitMatting,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 13.0,
                estimated_ram_mb: 64,
                sha256_hex: sha256_hex(b"capstudio-m13-modnet-portrait-fp16-onnx-v1"),
                sample_rate_hz: None,
            },
            DenoiseMattingDescriptor {
                model_id: "u2netp-cutout-onnx".to_string(),
                task: EnhanceMattingTask::PortraitMatting,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 4.6,
                estimated_ram_mb: 32,
                sha256_hex: sha256_hex(b"capstudio-m13-u2netp-cutout-onnx-v1"),
                sample_rate_hz: None,
            },
        ];
        for desc in defaults {
            reg.register(desc)?;
        }
        Ok(reg)
    }

    /// Registers a single model after enforcing banned-ID, SPDX license,
    /// SHA-256 format, weight-size cap, and device RAM ceiling invariants.
    pub fn register(&mut self, desc: DenoiseMattingDescriptor) -> OfflineAiResult<()> {
        validate_denoise_matting_model_id(&desc.model_id)?;
        SpdxModelLicenseFirewall::validate(&desc.model_id, &desc.license_spdx)?;
        validate_sha256_hex(&desc.model_id, &desc.sha256_hex)?;

        if !desc.weight_mib.is_finite() || desc.weight_mib <= 0.0 {
            return Err(OfflineAiError::InvalidArgument(format!("weight_mib must be positive for `{}`", desc.model_id)));
        }
        let max_weight = match desc.task {
            EnhanceMattingTask::SpeechDenoise => DENOISE_MOBILE_ONNX_CAP_MIB,
            EnhanceMattingTask::PortraitMatting => MATTING_MOBILE_ONNX_CAP_MIB,
        };
        if self.device_tier == DeviceTier::Mobile128Mb && desc.weight_mib > max_weight {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: desc.model_id.clone(),
                required_mb: desc.weight_mib.ceil() as u32,
                limit_mb: max_weight as u32,
            });
        }
        let ram_cap = match self.device_tier {
            DeviceTier::Mobile128Mb => MOBILE_RAM_CEILING_MB,
            DeviceTier::Desktop => 512,
        };
        if desc.estimated_ram_mb == 0 || desc.estimated_ram_mb > ram_cap {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: desc.model_id.clone(),
                required_mb: desc.estimated_ram_mb,
                limit_mb: ram_cap,
            });
        }
        self.models.insert(desc.model_id.clone(), desc);
        Ok(())
    }

    /// Activates one model sequentially (evicting any previously active model)
    /// after verifying payload SHA-256 integrity.
    pub fn activate_sequential(
        &mut self,
        model_id: &str,
        payload_bytes: &[u8],
    ) -> OfflineAiResult<&DenoiseMattingDescriptor> {
        let desc = self
            .models
            .get(model_id)
            .ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))?;
        let actual = sha256_hex(payload_bytes);
        if actual != desc.sha256_hex {
            return Err(OfflineAiError::IntegrityMismatch {
                model_id: model_id.to_string(),
                expected: desc.sha256_hex.clone(),
                actual,
            });
        }
        self.active_model_id = Some(model_id.to_string());
        self.models
            .get(model_id)
            .ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))
    }

    /// Returns the currently active sequential model ID, if any.
    #[must_use]
    pub fn active_model_id(&self) -> Option<&str> {
        self.active_model_id.as_deref()
    }

    /// Returns the number of registered models.
    #[must_use]
    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// Returns `true` when no models are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    /// Selects the optimal permissive denoiser preset for a sample rate.
    #[must_use]
    pub fn select_denoiser_for_rate(sample_rate_hz: u32) -> DenoiseOnnxModel {
        if sample_rate_hz <= 16_000 {
            DenoiseOnnxModel::GtcrnInt8
        } else {
            DenoiseOnnxModel::DeepFilterNet3
        }
    }

    /// Selects the optimal Apache-2.0 matting preset for preview, export, or cutout.
    #[must_use]
    pub fn select_matting_for_mode(
        is_export: bool,
        is_object_cutout: bool,
    ) -> PortraitMattingModel {
        if is_object_cutout {
            PortraitMattingModel::U2Netp
        } else if is_export {
            PortraitMattingModel::ModNetFp16
        } else {
            PortraitMattingModel::MediaPipeSelfie
        }
    }
}

/// Applies temporal exponential moving average (EMA) smoothing between the
/// previous and current single-channel `u8` portrait alpha mattes to eliminate
/// 60fps edge flicker while preserving fast motion responsiveness.
pub fn smooth_matte_ema(prev: &[u8], curr: &[u8], alpha: f32) -> OfflineAiResult<Vec<u8>> {
    if prev.is_empty() || prev.len() != curr.len() {
        return Err(OfflineAiError::InvalidArgument("matte buffers must be non-empty and equal length".to_string()));
    }
    if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) {
        return Err(OfflineAiError::InvalidArgument("EMA alpha must be finite and within [0.0, 1.0]".to_string()));
    }
    let inv = 1.0 - alpha;
    Ok(prev
        .iter()
        .zip(curr.iter())
        .map(|(&p, &c)| ((f32::from(c) * alpha + f32::from(p) * inv).round()).clamp(0.0, 255.0) as u8)
        .collect())
}
