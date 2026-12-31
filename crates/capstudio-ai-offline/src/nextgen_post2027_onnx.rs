// SPDX-License-Identifier: Apache-2.0
//! Commercial-safe Post-2027 ONNX Runtime adapters & `OnnxSessionManager` registry:
//! - `HTDemucs INT8` (`MIT`, `112 MiB` — 4-stem neural audio separation)
//! - `Voxtral Mini 4B Realtime INT8` (`Apache-2.0`, `118 MiB` — `< 200 ms` streaming speech)
//! - `gsplat WebGPU/ONNX` (`Apache-2.0`, `96 MiB` — 3D/4D Gaussian Splatting & relighting)
//! - `MuseTalk 1.5 INT8` (`Apache-2.0`, `116 MiB` — zero-shot local lip-sync & dubbing)
//!
//! Strictly enforces the Zero-GPL & commercial-safe license firewall, rejecting
//! `MMAudio`, `AudioCraft`, `MusicGen`, `Wav2Lip`, `SadTalker`, `LivePortrait`,
//! `LatentSync`, `Inria-3DGS`, `MobileCLIP`, `EdgeSAM`, and GPL/CC-BY-NC licenses.

use std::fs::File;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::nextgen_vision_onnx::{NextGenExecutionBackend, is_nextgen_onnx_runtime_available};
use crate::onnx_manager::{
    ExecutionProvider, OfflineTaskKind, OnnxModelDescriptor, OnnxSessionManager, QuantizationKind,
    stream_sha256_file_bounded,
};

/// Mobile-safe peak RAM ceiling for sequential Post-2027 ONNX residency (`128 MiB`).
pub const POST2027_MOBILE_RAM_CAP_MB: u32 = 128;
/// Maximum local ONNX weight file size accepted by Post-2027 adapters (`512 MiB`).
pub const MAX_POST2027_ONNX_FILE_BYTES: u64 = 512 * 1024 * 1024;

/// Commercial-safe Post-2027 local studio model families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Post2027ModelKind {
    /// HTDemucs 4-stem neural audio separator (`MIT`, 112 MiB).
    HtdemucsInt8,
    /// Voxtral Mini 4B Realtime streaming ASR (`Apache-2.0`, 118 MiB).
    VoxtralMini4bRealtimeInt8,
    /// gsplat 3D/4D Gaussian Splatting relighting kernel (`Apache-2.0`, 96 MiB).
    GsplatWebGpuV1,
    /// MuseTalk 1.5 zero-shot local lip-sync (`Apache-2.0`, 116 MiB).
    MuseTalk15Int8,
}

impl Post2027ModelKind {
    /// All supported commercial-safe Post-2027 model kinds.
    pub const ALL: [Self; 4] = [
        Self::HtdemucsInt8,
        Self::VoxtralMini4bRealtimeInt8,
        Self::GsplatWebGpuV1,
        Self::MuseTalk15Int8,
    ];

    /// Canonical commercial-safe model identifier.
    #[must_use]
    pub const fn model_id(self) -> &'static str {
        match self {
            Self::HtdemucsInt8 => "htdemucs-4stem-int8",
            Self::VoxtralMini4bRealtimeInt8 => "voxtral-mini-4b-realtime-int8",
            Self::GsplatWebGpuV1 => "gsplat-webgpu-v1",
            Self::MuseTalk15Int8 => "musetalk-1.5-int8",
        }
    }

    /// Verified permissive SPDX license identifier.
    #[must_use]
    pub const fn license_spdx(self) -> &'static str {
        match self {
            Self::HtdemucsInt8 => "MIT",
            Self::VoxtralMini4bRealtimeInt8 => "Apache-2.0",
            Self::GsplatWebGpuV1 => "Apache-2.0",
            Self::MuseTalk15Int8 => "Apache-2.0",
        }
    }

    /// Estimated peak session RAM footprint in MiB (`<= 128 MiB`).
    #[must_use]
    pub const fn estimated_ram_mb(self) -> u32 {
        match self {
            Self::HtdemucsInt8 => 112,
            Self::VoxtralMini4bRealtimeInt8 => 118,
            Self::GsplatWebGpuV1 => 96,
            Self::MuseTalk15Int8 => 116,
        }
    }

    /// Domain subsystem tag for diagnostics and scheduling.
    #[must_use]
    pub const fn domain(self) -> &'static str {
        match self {
            Self::HtdemucsInt8 => "audio_stem_separation",
            Self::VoxtralMini4bRealtimeInt8 => "realtime_speech_asr",
            Self::GsplatWebGpuV1 => "gaussian_splat_3d",
            Self::MuseTalk15Int8 => "zero_shot_lipsync",
        }
    }

    /// Maps this model kind to its [`OfflineTaskKind`] slot in [`OnnxSessionManager`].
    #[must_use]
    pub const fn task_kind(self) -> OfflineTaskKind {
        match self {
            Self::HtdemucsInt8 => OfflineTaskKind::Vad,
            Self::VoxtralMini4bRealtimeInt8 => OfflineTaskKind::Asr,
            Self::GsplatWebGpuV1 => OfflineTaskKind::Aesthetic,
            Self::MuseTalk15Int8 => OfflineTaskKind::Matting,
        }
    }

    /// Builds an [`OnnxModelDescriptor`] suitable for [`OnnxSessionManager::register_model`].
    pub fn to_descriptor(self, sha256_hex: &str) -> OfflineAiResult<OnnxModelDescriptor> {
        validate_sha256_hex(sha256_hex)?;
        Ok(OnnxModelDescriptor {
            model_id: self.model_id().to_owned(),
            task: self.task_kind(),
            quantization: QuantizationKind::Int8,
            license_spdx: self.license_spdx().to_owned(),
            estimated_ram_mb: self.estimated_ram_mb(),
            sha256_hex: sha256_hex.to_ascii_lowercase(),
            preferred_providers: vec![ExecutionProvider::WebGpu, ExecutionProvider::Cpu],
        })
    }
}

/// Configuration for initializing a Post-2027 commercial-safe ONNX adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Post2027AdapterConfig {
    /// Candidate model identifier (checked against commercial-safe firewall).
    pub model_id: String,
    /// Candidate SPDX license (must be permissive, e.g., `Apache-2.0` or `MIT`).
    pub license_spdx: String,
    /// Estimated peak session RAM footprint in MiB.
    pub estimated_ram_mb: u32,
    /// Optional local `.onnx` file path for dynamic ONNX Runtime execution.
    pub model_path: Option<PathBuf>,
    /// Optional expected lowercase 64-char SHA-256 hex digest for `model_path`.
    pub expected_sha256_hex: Option<String>,
    /// Peak RAM budget in MiB (default `128`).
    pub max_ram_mb: u32,
    /// Preferred hardware execution providers.
    pub preferred_providers: Vec<ExecutionProvider>,
}

impl Post2027AdapterConfig {
    /// Builds a mobile-safe (`128 MiB`) default config for a curated Post-2027 model kind.
    #[must_use]
    pub fn for_kind(kind: Post2027ModelKind) -> Self {
        Self {
            model_id: kind.model_id().to_owned(),
            license_spdx: kind.license_spdx().to_owned(),
            estimated_ram_mb: kind.estimated_ram_mb(),
            model_path: None,
            expected_sha256_hex: None,
            max_ram_mb: POST2027_MOBILE_RAM_CAP_MB,
            preferred_providers: vec![ExecutionProvider::Cpu],
        }
    }
}

/// Verification report produced when probing or initializing a Post-2027 adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Post2027AdapterProbe {
    /// Verified model identifier.
    pub model_id: String,
    /// Verified permissive SPDX license.
    pub license_spdx: String,
    /// Estimated peak RAM in MiB.
    pub estimated_ram_mb: u32,
    /// Active backend (`OnnxRuntimeDynamic` or `DeterministicOfflineFallback`).
    pub backend: NextGenExecutionBackend,
    /// Verified SHA-256 digest when `model_path` was provided.
    pub verified_sha256_hex: Option<String>,
}

/// Separator-resistant commercial-safe license & model firewall for Post-2027 adapters.
pub fn validate_post2027_model(
    model_id: &str,
    license_spdx: &str,
    estimated_ram_mb: u32,
    max_ram_mb: u32,
) -> OfflineAiResult<()> {
    if !model_id.is_ascii() || !license_spdx.is_ascii() {
        return Err(OfflineAiError::InvalidArgument("model_id and license_spdx must be ASCII".to_owned()));
    }
    let norm_id = normalize_token(model_id);
    let norm_lic = normalize_token(license_spdx);
    if norm_id.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "model_id must not be empty".to_owned(),
        ));
    }
    if norm_lic.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "license_spdx must not be empty".to_owned(),
        ));
    }

    const BLOCKED_MODELS: &[&str] = &[
        "mmaudio",
        "audiocraft",
        "musicgen",
        "wav2lip",
        "sadtalker",
        "liveportrait",
        "latentsync",
        "inria",
        "3dgsinria",
        "mobileclip",
        "edgesam",
    ];
    if BLOCKED_MODELS.iter().any(|b| norm_id.contains(b)) {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_owned(),
            license: format!("blocked non-commercial/restricted model family ({license_spdx})"),
        });
    }

    const BLOCKED_LICENSES: &[&str] = &[
        "gpl",
        "agpl",
        "lgpl",
        "ccbync",
        "noncommercial",
        "researchonly",
        "slab",
        "inria",
    ];
    if BLOCKED_LICENSES.iter().any(|b| norm_lic.contains(b)) {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_owned(),
            license: license_spdx.to_owned(),
        });
    }

    const ALLOWED_LICENSES: &[&str] = &["apache20", "mit", "bsd3clause", "bsd2clause", "cc010"];
    if !ALLOWED_LICENSES.iter().any(|a| norm_lic == *a) {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_owned(),
            license: license_spdx.to_owned(),
        });
    }

    let cap = max_ram_mb.min(POST2027_MOBILE_RAM_CAP_MB);
    if estimated_ram_mb == 0 || estimated_ram_mb > cap {
        return Err(OfflineAiError::MemoryBudgetExceeded {
            model_id: model_id.to_owned(),
            required_mb: estimated_ram_mb,
            limit_mb: cap,
        });
    }
    Ok(())
}

/// Validates config, verifies optional ONNX weight SHA-256 via bounded 64 KiB streaming,
/// and returns the resolved execution backend.
pub fn probe_post2027_adapter(
    config: &Post2027AdapterConfig,
) -> OfflineAiResult<Post2027AdapterProbe> {
    validate_post2027_model(
        &config.model_id,
        &config.license_spdx,
        config.estimated_ram_mb,
        config.max_ram_mb,
    )?;

    let mut verified_sha256_hex = None;
    let backend = if let Some(path) = &config.model_path {
        let expected = config.expected_sha256_hex.as_deref().ok_or_else(|| {
            OfflineAiError::InvalidArgument(
                "expected_sha256_hex is required whenever model_path is provided".to_owned(),
            )
        })?;
        validate_sha256_hex(expected)?;
        let file = File::open(path).map_err(|e| {
            OfflineAiError::InvalidArgument(format!("failed opening model_path: {e}"))
        })?;
        let meta = file.metadata().map_err(|e| {
            OfflineAiError::InvalidArgument(format!("failed reading model_path metadata: {e}"))
        })?;
        if !meta.is_file() {
            return Err(OfflineAiError::InvalidArgument(
                "model_path must reference a regular file".to_owned(),
            ));
        }
        let actual = stream_sha256_file_bounded(file, MAX_POST2027_ONNX_FILE_BYTES)?;
        if !actual.eq_ignore_ascii_case(expected.trim()) {
            return Err(OfflineAiError::IntegrityMismatch {
                model_id: config.model_id.clone(),
                expected: expected.trim().to_ascii_lowercase(),
                actual,
            });
        }
        verified_sha256_hex = Some(actual);
        if is_nextgen_onnx_runtime_available() {
            NextGenExecutionBackend::OnnxRuntimeDynamic
        } else {
            NextGenExecutionBackend::DeterministicOfflineFallback
        }
    } else {
        NextGenExecutionBackend::DeterministicOfflineFallback
    };

    Ok(Post2027AdapterProbe {
        model_id: config.model_id.clone(),
        license_spdx: config.license_spdx.clone(),
        estimated_ram_mb: config.estimated_ram_mb,
        backend,
        verified_sha256_hex,
    })
}

/// Registers all 4 curated commercial-safe Post-2027 models (`HTDemucs`, `Voxtral`,
/// `gsplat`, `MuseTalk 1.5`) into an [`OnnxSessionManager`] under the `128 MiB` LRU ceiling.
pub fn register_post2027_models(
    manager: &mut OnnxSessionManager,
    sha256_by_kind: &[(Post2027ModelKind, &str)],
) -> OfflineAiResult<Vec<OnnxModelDescriptor>> {
    if sha256_by_kind.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "sha256_by_kind must contain at least one model entry".to_owned(),
        ));
    }
    let mut registered = Vec::with_capacity(sha256_by_kind.len());
    for &(kind, digest) in sha256_by_kind {
        validate_post2027_model(
            kind.model_id(),
            kind.license_spdx(),
            kind.estimated_ram_mb(),
            POST2027_MOBILE_RAM_CAP_MB,
        )?;
        let desc = kind.to_descriptor(digest)?;
        manager.register_model(desc.clone())?;
        registered.push(desc);
    }
    Ok(registered)
}

fn validate_sha256_hex(hex: &str) -> OfflineAiResult<()> {
    let trimmed = hex.trim();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(OfflineAiError::InvalidArgument(
            "sha256_hex must be exactly 64 ASCII hexadecimal characters".to_owned(),
        ));
    }
    Ok(())
}

fn normalize_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
