// SPDX-License-Identifier: Apache-2.0

//! Offline quantized ONNX session manager contract for VAD, ASR, TTS, Matting, and Aesthetic scoring.

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{OfflineAiError, OfflineAiResult};

/// Supported local offline AI inference task categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfflineTaskKind {
    /// Voice Activity Detection (e.g. Silero VAD).
    Vad,
    /// Automatic Speech Recognition / word timestamps (e.g. Whisper / Moonshine ONNX).
    Asr,
    /// Offline neural Text-to-Speech (e.g. Kokoro-82M / Phonon 31M Apache-2.0).
    Tts,
    /// Real-time portrait background matting (e.g. ModNet / RMBG ONNX).
    Matting,
    /// Frame aesthetic & thumbnail sharpness scoring.
    Aesthetic,
    /// Multilingual semantic emoji embedding encoder (`ADR-005` Tier-2).
    SemanticEmojiEmbedding,
    /// Vision-language multimodal embedding encoder (e.g. SigLIP 2 Apache-2.0).
    VisionLanguageEmbedding,
}

/// Hardware execution provider priority for ONNX Runtime sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionProvider {
    /// Universal portable CPU fallback.
    Cpu,
    /// Apple Neural Engine / Metal via CoreML.
    CoreMl,
    /// Windows GPU via DirectML.
    DirectMl,
    /// Android NNAPI / QNN delegate.
    Nnapi,
    /// NVIDIA CUDA delegate.
    Cuda,
    /// Browser / cross-platform WebGPU EP.
    WebGpu,
}

/// Weight quantization format for memory-bounded devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuantizationKind {
    /// 4-bit integer quantized weights.
    Int4,
    /// 8-bit integer quantized weights.
    Int8,
    /// 16-bit half-precision floating point.
    Fp16,
    /// 32-bit full-precision floating point.
    Fp32,
}

/// Verified metadata for a registered offline ONNX model artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnnxModelDescriptor {
    /// Stable model identifier (e.g. `"silero_vad_v5_int8"`).
    pub model_id: String,
    /// Inference task category.
    pub task: OfflineTaskKind,
    /// Quantization format.
    pub quantization: QuantizationKind,
    /// Permissive SPDX license identifier (Zero-GPL enforced).
    pub license_spdx: String,
    /// Estimated peak RAM footprint in MiB when loaded.
    pub estimated_ram_mb: u32,
    /// Expected lowercase 64-char SHA-256 hex digest of the `.onnx` file.
    pub sha256_hex: String,
    /// Ordered preferred execution providers.
    pub preferred_providers: Vec<ExecutionProvider>,
}

/// Handle describing an active loaded ONNX session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveOnnxSession {
    /// Loaded model identifier.
    pub model_id: String,
    /// Task category.
    pub task: OfflineTaskKind,
    /// Selected execution provider for this host.
    pub provider: ExecutionProvider,
    /// Reserved RAM budget in MiB.
    pub reserved_ram_mb: u32,
}

/// RAM-bounded LRU session manager for CapStudio's offline ONNX models.
#[derive(Debug)]
pub struct OnnxSessionManager {
    max_ram_mb: u32,
    registry: BTreeMap<String, OnnxModelDescriptor>,
    active_sessions: BTreeMap<String, ActiveOnnxSession>,
    lru_order: VecDeque<String>,
}

impl OnnxSessionManager {
    /// Creates a new manager with a strict peak RAM budget in MiB.
    pub fn new(max_ram_mb: u32) -> OfflineAiResult<Self> {
        if max_ram_mb == 0 {
            return Err(OfflineAiError::InvalidArgument(
                "max_ram_mb must be greater than zero".to_string(),
            ));
        }
        Ok(Self {
            max_ram_mb,
            registry: BTreeMap::new(),
            active_sessions: BTreeMap::new(),
            lru_order: VecDeque::new(),
        })
    }

    /// Validates Zero-GPL license & SHA-256 format and registers an ONNX model descriptor.
    pub fn register_model(&mut self, desc: OnnxModelDescriptor) -> OfflineAiResult<()> {
        if desc.model_id.trim().is_empty() {
            return Err(OfflineAiError::InvalidArgument(
                "model_id must not be empty".to_string(),
            ));
        }
        if !is_permissive_spdx(&desc.license_spdx) {
            return Err(OfflineAiError::DisallowedLicense {
                model_id: desc.model_id,
                license: desc.license_spdx,
            });
        }
        crate::multimodal_embedding_registry::validate_commercial_multimodal_model(
            &desc.model_id,
            &desc.license_spdx,
        )?;
        if desc.sha256_hex.len() != 64
            || !desc.sha256_hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(OfflineAiError::InvalidArgument(format!(
                "invalid sha256_hex for model `{}`",
                desc.model_id
            )));
        }
        if desc.estimated_ram_mb == 0 {
            return Err(OfflineAiError::InvalidArgument(
                "estimated_ram_mb must be greater than zero".to_string(),
            ));
        }

        self.unload_session(&desc.model_id);
        self.registry.insert(desc.model_id.clone(), desc);
        Ok(())
    }

    /// Verifies raw ONNX model bytes against the registered SHA-256 digest.
    pub fn verify_model_weights(&self, model_id: &str, bytes: &[u8]) -> OfflineAiResult<()> {
        let desc = self
            .registry
            .get(model_id)
            .ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))?;
        let actual = sha256_hex(bytes);
        if !actual.eq_ignore_ascii_case(&desc.sha256_hex) {
            return Err(OfflineAiError::IntegrityMismatch {
                model_id: model_id.to_string(),
                expected: desc.sha256_hex.clone(),
                actual,
            });
        }
        Ok(())
    }

    /// Loads (or reuses) a session for `model_id`, evicting LRU sessions if needed to stay within `max_ram_mb`.
    pub fn acquire_session(
        &mut self,
        model_id: &str,
        available_providers: &[ExecutionProvider],
    ) -> OfflineAiResult<ActiveOnnxSession> {
        let desc = self
            .registry
            .get(model_id)
            .ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))?
            .clone();

        if let Some(existing) = self.active_sessions.get(model_id).cloned() {
            self.touch_lru(model_id);
            return Ok(existing);
        }

        if desc.estimated_ram_mb > self.max_ram_mb {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: desc.model_id,
                required_mb: desc.estimated_ram_mb,
                limit_mb: self.max_ram_mb,
            });
        }

        while self.active_ram_mb().saturating_add(desc.estimated_ram_mb) > self.max_ram_mb {
            let Some(oldest) = self.lru_order.pop_front() else {
                break;
            };
            self.active_sessions.remove(&oldest);
        }

        let provider = desc
            .preferred_providers
            .iter()
            .copied()
            .find(|p| available_providers.contains(p))
            .unwrap_or(ExecutionProvider::Cpu);

        let session = ActiveOnnxSession {
            model_id: desc.model_id.clone(),
            task: desc.task,
            provider,
            reserved_ram_mb: desc.estimated_ram_mb,
        };
        self.active_sessions
            .insert(desc.model_id.clone(), session.clone());
        self.lru_order.push_back(desc.model_id);
        Ok(session)
    }

    /// Unloads an active session and reclaims its RAM budget.
    pub fn unload_session(&mut self, model_id: &str) -> bool {
        self.lru_order.retain(|id| id != model_id);
        self.active_sessions.remove(model_id).is_some()
    }

    /// Returns `true` if `model_id` is currently registered in this session manager.
    #[must_use]
    pub fn is_registered(&self, model_id: &str) -> bool {
        self.registry.contains_key(model_id)
    }

    /// Registers a standard `WhisperModelTier` descriptor using its verified RAM and MIT metadata.
    pub fn register_whisper_tier(
        &mut self,
        tier: crate::vad_diarization::WhisperModelTier,
        sha256_hex: String,
        preferred_providers: Vec<ExecutionProvider>,
    ) -> OfflineAiResult<()> {
        let spec = tier.spec();
        self.register_model(OnnxModelDescriptor {
            model_id: spec.model_id.to_string(),
            task: OfflineTaskKind::Asr,
            quantization: spec.quantization,
            license_spdx: spec.license_spdx.to_string(),
            estimated_ram_mb: spec.estimated_ram_mb,
            sha256_hex,
            preferred_providers,
        })
    }

    /// Returns total RAM in MiB reserved by currently active sessions.
    #[must_use]
    pub fn active_ram_mb(&self) -> u32 {
        self.active_sessions
            .values()
            .fold(0u32, |acc, s| acc.saturating_add(s.reserved_ram_mb))
    }

    /// Returns the number of currently loaded sessions.
    #[must_use]
    pub fn active_session_count(&self) -> usize {
        self.active_sessions.len()
    }

    fn touch_lru(&mut self, model_id: &str) {
        self.lru_order.retain(|id| id != model_id);
        self.lru_order.push_back(model_id.to_string());
    }
}

fn is_permissive_spdx(spdx: &str) -> bool {
    let norm = spdx.trim();
    matches!(
        norm,
        "Apache-2.0" | "MIT" | "BSD-2-Clause" | "BSD-3-Clause" | "CC0-1.0" | "ISC" | "MIT OR Apache-2.0" | "Apache-2.0 OR MIT"
    )
}

/// Streams up to `max_bytes` from an already-opened regular file into SHA-256 without loading it into RAM.
pub(crate) fn stream_sha256_file_bounded(
    file: std::fs::File,
    max_bytes: u64,
) -> OfflineAiResult<String> {
    use std::io::Read;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut reader = file.take(max_bytes.saturating_add(1));
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65_536];
    let mut total = 0u64;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| OfflineAiError::InvalidArgument(format!("unable to read model bytes: {e}")))?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > max_bytes {
            return Err(OfflineAiError::InvalidArgument(
                "model file grew past maximum size cap".to_string(),
            ));
        }
        hasher.update(&buf[..n]);
    }
    if total == 0 {
        return Err(OfflineAiError::InvalidArgument("model file is empty".to_string()));
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for &b in &digest {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    Ok(out)
}

/// Computes lowercase hex-encoded SHA-256 digest of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for &b in &digest {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}
