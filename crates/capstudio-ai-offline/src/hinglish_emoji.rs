// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! M10.5 Roman Hinglish STT & `ADR-005` multilingual semantic emoji pipeline:
//! - Commercial-safe `<128 MiB` model catalog (`whisper-hinglish-tiny-onnx` MIT `102 MiB` and
//!   `paraphrase-multilingual-MiniLM-L12-v2-int8` Apache-2.0 `118 MiB`)
//! - Fail-closed SPDX license firewall audit rejecting `Meta MMS-300M` (`CC-BY-NC-4.0`) and
//!   `SenseVoice Small` (`FunASR MODEL_LICENSE`)
//! - Three-tier `HinglishEmojiMatcher` (Tier-1 CLDR/Hinglish idiom & custom UHD pack aliases ->
//!   Tier-2 cosine-similarity semantic vector fallback -> Tier-3 opt-in cloud fallback descriptor)

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::{ExecutionProvider, QuantizationKind};
use crate::stt_diarization::{
    MOBILE_RAM_CEILING_MB, ModelManifestEntry, SequentialSessionOrchestrator,
    SpdxModelLicenseFirewall,
};

mod matcher;

pub use self::matcher::{
    CloudFallbackDescriptor, DEFAULT_EMOJI_PACK_ID, EmojiMatchTier, HinglishEmojiHit,
    HinglishEmojiMatcher, HinglishEmojiResolution,
};

/// Verified commercial-safe M10.5 on-device models respecting `<128 MiB` sequential RAM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HinglishPipelineModel {
    /// Hindi audio -> Roman-script Hinglish STT (`MIT`, `102 MiB`).
    WhisperHinglishTinyOnnx,
    /// `ADR-005` Tier-2 multilingual semantic emoji encoder (`Apache-2.0`, `118 MiB`).
    ParaphraseMultilingualMiniLmL12V2Int8,
}

impl HinglishPipelineModel {
    /// Returns all verified M10.5 Hinglish STT and multilingual emoji models.
    #[must_use]
    pub const fn all() -> [Self; 2] {
        [
            Self::WhisperHinglishTinyOnnx,
            Self::ParaphraseMultilingualMiniLmL12V2Int8,
        ]
    }

    /// Returns the canonical catalog identifier for this model.
    #[must_use]
    pub const fn model_id(self) -> &'static str {
        match self {
            Self::WhisperHinglishTinyOnnx => "whisper-hinglish-tiny-onnx",
            Self::ParaphraseMultilingualMiniLmL12V2Int8 => {
                "paraphrase-multilingual-MiniLM-L12-v2-int8"
            }
        }
    }

    /// Returns the verified permissive SPDX license identifier (`MIT` or `Apache-2.0`).
    #[must_use]
    pub const fn license_spdx(self) -> &'static str {
        match self {
            Self::WhisperHinglishTinyOnnx => "MIT",
            Self::ParaphraseMultilingualMiniLmL12V2Int8 => "Apache-2.0",
        }
    }

    /// Returns the estimated peak RAM footprint in MiB (`< 128 MiB` individually).
    #[must_use]
    pub const fn footprint_mb(self) -> u32 {
        match self {
            Self::WhisperHinglishTinyOnnx => 102,
            Self::ParaphraseMultilingualMiniLmL12V2Int8 => 118,
        }
    }

    /// Builds a `ModelManifestEntry` ready for `SequentialSessionOrchestrator`.
    #[must_use]
    pub fn manifest_entry(self, sha256_hex: impl Into<String>) -> ModelManifestEntry {
        let display_name = match self {
            Self::WhisperHinglishTinyOnnx => "Whisper Hinglish Tiny ONNX (Hindi -> Roman Hinglish)",
            Self::ParaphraseMultilingualMiniLmL12V2Int8 => {
                "Paraphrase Multilingual MiniLM-L12-v2 INT8"
            }
        };
        let footprint_mb = self.footprint_mb();
        ModelManifestEntry {
            model_id: self.model_id().to_string(),
            display_name: display_name.to_string(),
            quantization: QuantizationKind::Int8,
            license_spdx: self.license_spdx().to_string(),
            footprint_mb,
            artifact_size_kb: footprint_mb * 1_024,
            desktop_only: false,
            sha256_hex: sha256_hex.into(),
            preferred_providers: vec![
                ExecutionProvider::CoreMl,
                ExecutionProvider::Nnapi,
                ExecutionProvider::DirectMl,
                ExecutionProvider::Cpu,
            ],
        }
    }
}

/// Non-commercial or custom-licensed models explicitly audited and blocked fail-closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockedModelAuditEntry {
    /// Model identifier.
    pub model_id: &'static str,
    /// Disallowed license string rejected by `SpdxModelLicenseFirewall`.
    pub disallowed_license: &'static str,
    /// Short audit rationale.
    pub reason: &'static str,
}

/// Explicitly audited models blocked by CapStudio's Zero-GPL / Zero-NC license firewall.
pub const BLOCKED_NON_COMMERCIAL_MODELS: [BlockedModelAuditEntry; 2] = [
    BlockedModelAuditEntry {
        model_id: "meta-mms-300m",
        disallowed_license: "CC-BY-NC-4.0",
        reason: "Non-commercial CC-BY-NC-4.0 license forbidden in commercial CapStudio builds",
    },
    BlockedModelAuditEntry {
        model_id: "sensevoice-small",
        disallowed_license: "FunASR MODEL_LICENSE",
        reason: "Custom non-SPDX FunASR MODEL_LICENSE rejected fail-closed",
    },
];

/// Registers both verified M10.5 models (`whisper-hinglish-tiny-onnx` and
/// `paraphrase-multilingual-MiniLM-L12-v2-int8`) into a `SequentialSessionOrchestrator`.
pub fn register_hinglish_models(
    orchestrator: &mut SequentialSessionOrchestrator,
    hinglish_stt_sha256: impl Into<String>,
    minilm_emoji_sha256: impl Into<String>,
) -> OfflineAiResult<()> {
    orchestrator.register_manifest(
        HinglishPipelineModel::WhisperHinglishTinyOnnx.manifest_entry(hinglish_stt_sha256),
    )?;
    orchestrator.register_manifest(
        HinglishPipelineModel::ParaphraseMultilingualMiniLmL12V2Int8
            .manifest_entry(minilm_emoji_sha256),
    )?;
    Ok(())
}

/// Verifies whether `models` could ever be held resident simultaneously under `ram_ceiling_mb`.
///
/// Fails closed with `OfflineAiError::MemoryBudgetExceeded` whenever the combined footprint
/// exceeds `ram_ceiling_mb` (e.g., `102 + 118 = 220 MiB > 128 MiB` on mobile), enforcing
/// single-session sequential eviction via `SequentialSessionOrchestrator`.
pub fn validate_simultaneous_ram_budget(
    models: &[HinglishPipelineModel],
    ram_ceiling_mb: u32,
) -> OfflineAiResult<u32> {
    let mut total_mb = 0_u32;
    for &model in models {
        total_mb = total_mb.saturating_add(model.footprint_mb());
        if total_mb > ram_ceiling_mb {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: model.model_id().to_string(),
                required_mb: total_mb,
                limit_mb: ram_ceiling_mb,
            });
        }
    }
    Ok(total_mb)
}

/// Confirms every entry in `BLOCKED_NON_COMMERCIAL_MODELS` is rejected fail-closed by
/// `SpdxModelLicenseFirewall`.
pub fn verify_blocked_non_commercial_models_rejected() -> OfflineAiResult<()> {
    for entry in BLOCKED_NON_COMMERCIAL_MODELS {
        if SpdxModelLicenseFirewall::validate(entry.model_id, entry.disallowed_license).is_ok() {
            return Err(OfflineAiError::InvalidArgument(format!(
                "firewall failed to block `{}` ({})",
                entry.model_id, entry.disallowed_license
            )));
        }
    }
    Ok(())
}

/// Mobile RAM ceiling re-exported for callers validating M10.5 sequential execution.
pub const HINGLISH_MOBILE_RAM_CEILING_MB: u32 = MOBILE_RAM_CEILING_MB;
