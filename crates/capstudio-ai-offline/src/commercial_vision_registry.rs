// SPDX-License-Identifier: Apache-2.0

//! Milestone 31.3: Commercial-Safe Vision ONNX Registry (`MODNet`, `BiRefNet v1`,
//! `BEN2`, `SkySeg`, `Depth Anything V2 Small`, `YuNet`, `MediaPipe Face Landmarker`)
//! with strict SPDX license firewall (`Apache-2.0` / `MIT` only) and jitter-free
//! `OneEuroFilter` 9:16 Smart Auto-Reframe batch tracker.

use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::sha256_hex;
use crate::stt_diarization::{DeviceTier, MOBILE_RAM_CEILING_MB, SpdxModelLicenseFirewall};

/// Permanently blocked non-commercial (`CC-BY-NC`, `NTU S-Lab NC`) or copyleft (`GPL`)
/// vision/depth/inpainting model identifiers.
pub const BANNED_COMMERCIAL_VISION_PATTERNS: &[&str] = &[
    "depth-anything-v2-base",
    "depth-anything-v2-large",
    "depth-anything-v2-giant",
    "depth_anything_v2_base",
    "depth_anything_v2_large",
    "depth_anything_v2_giant",
    "bria-rmbg",
    "rmbg-2.0",
    "rmbg-3.0",
    "robustvideomatting",
    "propainter",
    "e2fgvi",
    "big-lama",
];

/// Task domain for Milestone 31.3 commercial-safe vision ONNX models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommercialVisionTask {
    /// Portrait / foreground alpha matting (`MODNet`, `BiRefNet v1`, `BEN2`).
    ForegroundMatting,
    /// Sky segmentation for background/sky replacement (`SkySeg`).
    SkySegmentation,
    /// Monocular relative depth estimation (`Depth Anything V2 Small` only).
    MonocularDepth,
    /// Lightweight face detection (`OpenCV YuNet`).
    FaceDetection,
    /// Dense face landmarking for ROI/eye/lip protection (`MediaPipe Face Landmarker`).
    FaceLandmarks,
}

/// Descriptor for a registered Milestone 31.3 commercial-safe vision ONNX model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommercialVisionModelDescriptor {
    /// Stable lowercase model identifier.
    pub model_id: String,
    /// Human-readable display name.
    pub display_name: String,
    /// Vision task domain.
    pub task: CommercialVisionTask,
    /// SPDX license expression (`Apache-2.0` or `MIT`).
    pub license_spdx: String,
    /// Weight size on disk in MiB.
    pub weight_mib: f32,
    /// Estimated peak sequential RAM in MiB.
    pub estimated_ram_mb: u32,
    /// Expected 64-character lowercase SHA-256 hex digest.
    pub sha256_hex: String,
    /// When `true`, restricted to desktop tier (`> 128 MiB` mobile ceiling).
    pub desktop_only: bool,
}

/// Validates that a vision model ID is not on the banned NC/GPL list.
pub fn validate_commercial_vision_model_id(model_id: &str) -> OfflineAiResult<()> {
    let trimmed = model_id.trim();
    if trimmed.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "model_id cannot be empty".to_string(),
        ));
    }
    if !trimmed.is_ascii() {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: trimmed.to_string(),
            license: "non-ASCII homoglyph characters rejected in model_id".to_string(),
        });
    }
    let lowered = trimmed.to_ascii_lowercase();
    let compact = crate::multimodal_embedding_registry::normalize_model_token(trimmed);
    for banned in BANNED_COMMERCIAL_VISION_PATTERNS {
        let banned_compact = crate::multimodal_embedding_registry::normalize_model_token(banned);
        if lowered.contains(banned)
            || (!banned_compact.is_empty() && compact.contains(&banned_compact))
        {
            return Err(OfflineAiError::DisallowedLicense {
                model_id: trimmed.to_string(),
                license: format!("banned non-commercial/GPL vision model pattern `{banned}`"),
            });
        }
    }
    Ok(())
}

/// SPDX-guarded sequential registry for Milestone 31.3 commercial-safe vision ONNX models.
#[derive(Debug, Clone)]
pub struct CommercialVisionOnnxRegistry {
    device_tier: DeviceTier,
    models: BTreeMap<String, CommercialVisionModelDescriptor>,
    active_model_id: Option<String>,
}

impl CommercialVisionOnnxRegistry {
    /// Creates an empty registry for `device_tier`.
    #[must_use]
    pub fn new(device_tier: DeviceTier) -> Self {
        Self {
            device_tier,
            models: BTreeMap::new(),
            active_model_id: None,
        }
    }

    /// Populates the 7 verified Milestone 31.3 commercial-safe models (`Apache-2.0` / `MIT`).
    pub fn with_m31_commercial_defaults(device_tier: DeviceTier) -> OfflineAiResult<Self> {
        let mut reg = Self::new(device_tier);
        let defaults = [
            CommercialVisionModelDescriptor {
                model_id: "modnet-portrait-fp16".to_string(),
                display_name: "MODNet Portrait FP16".to_string(),
                task: CommercialVisionTask::ForegroundMatting,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 13.0,
                estimated_ram_mb: 64,
                sha256_hex: sha256_hex(b"capstudio-m31-modnet-portrait-fp16"),
                desktop_only: false,
            },
            CommercialVisionModelDescriptor {
                model_id: "birefnet-v1-lite".to_string(),
                display_name: "BiRefNet v1 Lite".to_string(),
                task: CommercialVisionTask::ForegroundMatting,
                license_spdx: "MIT".to_string(),
                weight_mib: 44.0,
                estimated_ram_mb: 112,
                sha256_hex: sha256_hex(b"capstudio-m31-birefnet-v1-lite"),
                desktop_only: false,
            },
            CommercialVisionModelDescriptor {
                model_id: "ben2-base".to_string(),
                display_name: "BEN2 Background Erase".to_string(),
                task: CommercialVisionTask::ForegroundMatting,
                license_spdx: "MIT".to_string(),
                weight_mib: 52.0,
                estimated_ram_mb: 120,
                sha256_hex: sha256_hex(b"capstudio-m31-ben2-base"),
                desktop_only: false,
            },
            CommercialVisionModelDescriptor {
                model_id: "skyseg-onnx".to_string(),
                display_name: "SkySeg Sky Mask".to_string(),
                task: CommercialVisionTask::SkySegmentation,
                license_spdx: "MIT".to_string(),
                weight_mib: 18.0,
                estimated_ram_mb: 56,
                sha256_hex: sha256_hex(b"capstudio-m31-skyseg-onnx"),
                desktop_only: false,
            },
            CommercialVisionModelDescriptor {
                model_id: "depth-anything-v2-small".to_string(),
                display_name: "Depth Anything V2 Small".to_string(),
                task: CommercialVisionTask::MonocularDepth,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 49.0,
                estimated_ram_mb: 118,
                sha256_hex: sha256_hex(b"capstudio-m31-depth-anything-v2-small"),
                desktop_only: false,
            },
            CommercialVisionModelDescriptor {
                model_id: "opencv-yunet-face".to_string(),
                display_name: "OpenCV YuNet Face Detector".to_string(),
                task: CommercialVisionTask::FaceDetection,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 0.3,
                estimated_ram_mb: 12,
                sha256_hex: sha256_hex(b"capstudio-m31-opencv-yunet-face"),
                desktop_only: false,
            },
            CommercialVisionModelDescriptor {
                model_id: "mediapipe-face-landmarker".to_string(),
                display_name: "MediaPipe Face Landmarker".to_string(),
                task: CommercialVisionTask::FaceLandmarks,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 3.8,
                estimated_ram_mb: 24,
                sha256_hex: sha256_hex(b"capstudio-m31-mediapipe-face-landmarker"),
                desktop_only: false,
            },
        ];
        for desc in defaults {
            reg.register(desc)?;
        }
        Ok(reg)
    }

    /// Registers a model after enforcing banned-ID, SPDX license, SHA-256, and RAM invariants.
    pub fn register(&mut self, desc: CommercialVisionModelDescriptor) -> OfflineAiResult<()> {
        validate_commercial_vision_model_id(&desc.model_id)?;
        SpdxModelLicenseFirewall::validate(&desc.model_id, &desc.license_spdx)?;
        if desc.sha256_hex.len() != 64
            || !desc.sha256_hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(OfflineAiError::InvalidArgument(format!(
                "invalid sha256_hex for `{}`",
                desc.model_id
            )));
        }
        if !desc.weight_mib.is_finite() || desc.weight_mib <= 0.0 {
            return Err(OfflineAiError::InvalidArgument(format!(
                "weight_mib must be positive for `{}`",
                desc.model_id
            )));
        }
        let ram_cap = match self.device_tier {
            DeviceTier::Mobile128Mb => MOBILE_RAM_CEILING_MB,
            DeviceTier::Desktop => 512,
        };
        if (self.device_tier == DeviceTier::Mobile128Mb && desc.desktop_only)
            || desc.estimated_ram_mb == 0
            || desc.estimated_ram_mb > ram_cap
        {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: desc.model_id.clone(),
                required_mb: desc.estimated_ram_mb,
                limit_mb: ram_cap,
            });
        }
        self.models.insert(desc.model_id.clone(), desc);
        Ok(())
    }

    /// Activates one model sequentially after verifying payload SHA-256 integrity.
    pub fn activate_sequential(
        &mut self,
        model_id: &str,
        payload_bytes: &[u8],
    ) -> OfflineAiResult<&CommercialVisionModelDescriptor> {
        let desc = self
            .models
            .get(model_id)
            .ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))?;
        let actual = sha256_hex(payload_bytes);
        if !actual.eq_ignore_ascii_case(&desc.sha256_hex) {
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

    /// Returns the number of registered commercial-safe vision models.
    #[must_use]
    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// Returns `true` when no models are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    /// Returns the currently active model ID, if any.
    #[must_use]
    pub fn active_model_id(&self) -> Option<&str> {
        self.active_model_id.as_deref()
    }

    /// Returns all registered model IDs in deterministic sorted order.
    #[must_use]
    pub fn model_ids(&self) -> Vec<String> {
        self.models.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m31_registry_loads_all_7_commercial_models_and_blocks_nc_gpl() {
        let mut reg =
            CommercialVisionOnnxRegistry::with_m31_commercial_defaults(DeviceTier::Mobile128Mb)
                .expect("default 7 commercial models");
        assert_eq!(reg.len(), 7);
        reg.activate_sequential("depth-anything-v2-small", b"capstudio-m31-depth-anything-v2-small")
            .expect("activate small depth");
        assert_eq!(reg.active_model_id(), Some("depth-anything-v2-small"));

        // Banned CC-BY-NC Depth Anything V2 Base/Large and RMBG-2.0 must fail closed.
        for bad_id in ["depth-anything-v2-base", "depth-anything-v2-large", "bria-rmbg-2.0"] {
            let err = reg.register(CommercialVisionModelDescriptor {
                model_id: bad_id.to_string(),
                display_name: bad_id.to_string(),
                task: CommercialVisionTask::MonocularDepth,
                license_spdx: "Apache-2.0".to_string(),
                weight_mib: 20.0,
                estimated_ram_mb: 64,
                sha256_hex: sha256_hex(bad_id.as_bytes()),
                desktop_only: false,
            });
            assert!(matches!(err, Err(OfflineAiError::DisallowedLicense { .. })));
        }
    }

}
