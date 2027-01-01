// SPDX-License-Identifier: Apache-2.0
//! Commercial-safe Apache-2.0 registry for multimodal embedding, interactive
//! segmentation, and video depth models with explicit non-commercial firewall.

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::{ExecutionProvider, OfflineTaskKind, OnnxModelDescriptor, QuantizationKind};

/// Explicitly banned non-commercial or copyleft model identifiers/prefixes.
pub const BANNED_NONCOMMERCIAL_MODELS: &[&str] = &[
    "mobileclip",
    "edgesam",
    "depth-anything-v2-base",
    "depth-anything-v2-large",
    "depth-anything-v2-giant",
    "video-depth-anything-base",
    "video-depth-anything-large",
    "mmaudio",
];

/// Device residency tier for multimodal ONNX models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MultimodalDeviceTier {
    /// Fits sequentially within CapStudio's `< 128 MiB` mobile RAM ceiling.
    Mobile128Mb,
    /// Desktop-only model exceeding the `128 MiB` mobile ceiling.
    DesktopOnly,
}

/// Verified Apache-2.0 multimodal model entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultimodalModelSpec {
    /// Unique stable model identifier.
    pub model_id: String,
    /// Offline AI task category.
    pub task: OfflineTaskKind,
    /// Verified permissive SPDX license (`Apache-2.0`).
    pub license_spdx: String,
    /// Embedding or mask backbone quantization.
    pub quantization: QuantizationKind,
    /// Output embedding dimension (`0` for dense mask/depth models).
    pub embedding_dim: u32,
    /// Estimated peak session RAM in MiB.
    pub estimated_ram_mb: u32,
    /// Target hardware residency tier.
    pub tier: MultimodalDeviceTier,
}

/// Returns the curated commercial-safe Apache-2.0 multimodal model catalog.
pub fn commercial_safe_multimodal_models() -> Vec<MultimodalModelSpec> {
    vec![
        MultimodalModelSpec {
            model_id: "siglip2-base-patch16-int8".to_string(),
            task: OfflineTaskKind::VisionLanguageEmbedding,
            license_spdx: "Apache-2.0".to_string(),
            quantization: QuantizationKind::Int8,
            embedding_dim: 768,
            estimated_ram_mb: 118,
            tier: MultimodalDeviceTier::Mobile128Mb,
        },
        MultimodalModelSpec {
            model_id: "siglip2-so400m-int8".to_string(),
            task: OfflineTaskKind::VisionLanguageEmbedding,
            license_spdx: "Apache-2.0".to_string(),
            quantization: QuantizationKind::Int8,
            embedding_dim: 1152,
            estimated_ram_mb: 390,
            tier: MultimodalDeviceTier::DesktopOnly,
        },
        MultimodalModelSpec {
            model_id: "sam2.1-hiera-tiny-int8".to_string(),
            task: OfflineTaskKind::Matting,
            license_spdx: "Apache-2.0".to_string(),
            quantization: QuantizationKind::Int8,
            embedding_dim: 0,
            estimated_ram_mb: 96,
            tier: MultimodalDeviceTier::Mobile128Mb,
        },
        MultimodalModelSpec {
            model_id: "video-depth-anything-small-int8".to_string(),
            task: OfflineTaskKind::Matting,
            license_spdx: "Apache-2.0".to_string(),
            quantization: QuantizationKind::Int8,
            embedding_dim: 0,
            estimated_ram_mb: 88,
            tier: MultimodalDeviceTier::Mobile128Mb,
        },
    ]
}

/// Strip non-ASCII-alphanumeric separators and lowercase for separator-resistant firewall matching.
pub(crate) fn normalize_model_token(raw: &str) -> String {
    raw.bytes()
        .filter(u8::is_ascii_alphanumeric)
        .map(|b| b.to_ascii_lowercase() as char)
        .collect()
}

/// Verify a candidate model ID and SPDX license against the Zero-GPL & commercial firewall.
pub fn validate_commercial_multimodal_model(
    model_id: &str,
    license_spdx: &str,
) -> OfflineAiResult<()> {
    if !model_id.is_ascii() || !license_spdx.is_ascii() {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_string(),
            license: "non-ASCII homoglyph characters rejected".to_string(),
        });
    }
    let lower = model_id.trim().to_ascii_lowercase();
    let compact = normalize_model_token(model_id);
    if lower.is_empty() || compact.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "model_id must be non-empty".to_string(),
        ));
    }
    if BANNED_NONCOMMERCIAL_MODELS.iter().any(|pat| {
        let pat_compact = normalize_model_token(pat);
        lower.contains(pat) || (!pat_compact.is_empty() && compact.contains(&pat_compact))
    }) {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_string(),
            license: format!("blocked non-commercial model ({license_spdx})"),
        });
    }
    if !matches!(
        license_spdx,
        "Apache-2.0" | "MIT" | "BSD-2-Clause" | "BSD-3-Clause" | "CC0-1.0"
    ) {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_string(),
            license: license_spdx.to_string(),
        });
    }
    Ok(())
}

/// Convert a [`MultimodalModelSpec`] into an [`OnnxModelDescriptor`] ready for registration.
pub fn to_onnx_descriptor(
    spec: &MultimodalModelSpec,
    sha256_hex: String,
) -> OfflineAiResult<OnnxModelDescriptor> {
    validate_commercial_multimodal_model(&spec.model_id, &spec.license_spdx)?;
    Ok(OnnxModelDescriptor {
        model_id: spec.model_id.clone(),
        task: spec.task,
        quantization: spec.quantization,
        license_spdx: spec.license_spdx.clone(),
        estimated_ram_mb: spec.estimated_ram_mb,
        sha256_hex,
        preferred_providers: vec![ExecutionProvider::Cpu],
    })
}
