// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Milestone 7 `<128 MiB` on-device AI model catalog, fail-closed SPDX license firewall,
//! sequential single-session ONNX orchestrator, and 256-dim L2-normalized cosine
//! Agglomerative Hierarchical Clustering (AHC) for WeSpeaker speaker diarization.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::{ExecutionProvider, QuantizationKind, sha256_hex};

/// Strict mobile RAM ceiling in MiB for sequential on-device ONNX execution.
pub const MOBILE_RAM_CEILING_MB: u32 = 128;

/// Standard WeSpeaker VoxCeleb ResNet34 speaker embedding dimension.
pub const WESPEAKER_EMBEDDING_DIM: usize = 256;

/// Exhaustive allowlist of permissive SPDX identifiers permitted by the fail-closed firewall.
pub const ALLOWED_SPDX_LICENSES: [&str; 5] = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "CC0-1.0",
];

/// Fail-closed SPDX license firewall enforcing CapStudio's Zero-GPL / Zero-NC model policy.
///
/// Only `{MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, CC0-1.0}` are accepted; `GPL`, `LGPL`,
/// `AGPL`, `CC-BY-NC`, `FunASR MODEL_LICENSE`, and any unlisted or empty strings are blocked.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpdxModelLicenseFirewall;

impl SpdxModelLicenseFirewall {
    /// Returns `true` iff `license_spdx` is in `ALLOWED_SPDX_LICENSES` and not explicitly blocked.
    #[must_use]
    pub fn is_allowed(license_spdx: &str) -> bool {
        let trimmed = license_spdx.trim();
        !trimmed.is_empty() && !Self::is_explicitly_blocked(trimmed) && ALLOWED_SPDX_LICENSES.contains(&trimmed)
    }

    /// Returns `true` if `license_spdx` matches an explicitly prohibited license family.
    #[must_use]
    pub fn is_explicitly_blocked(license_spdx: &str) -> bool {
        let u = license_spdx.trim().to_ascii_uppercase();
        u.contains("GPL") || u.contains("LGPL") || u.contains("AGPL") || u.contains("CC-BY-NC") || u.contains("FUNASR") || u.contains("MODEL_LICENSE")
    }

    /// Validates `license_spdx` for `model_id`, failing closed with `DisallowedLicense`.
    pub fn validate(model_id: &str, license_spdx: &str) -> OfflineAiResult<()> {
        if Self::is_allowed(license_spdx) {
            Ok(())
        } else {
            Err(OfflineAiError::DisallowedLicense { model_id: model_id.to_string(), license: license_spdx.to_string() })
        }
    }
}

/// Target hardware memory tier for the sequential session orchestrator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceTier {
    /// Mobile/edge profile enforcing the strict `128 MiB` ceiling and blocking desktop-only models.
    Mobile128Mb,
    /// Desktop/workstation profile permitting larger models up to a configured RAM ceiling.
    Desktop,
}

/// Verified Milestone 7 STT and speaker-embedding model roster.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Milestone7SttModel {
    /// Moonshine Tiny ONNX INT8 (~50 MB, MIT, mobile-eligible).
    MoonshineTinyOnnx,
    /// Whisper Tiny INT8 ONNX (~35 MB, MIT, mobile-eligible).
    WhisperTinyInt8Onnx,
    /// Whisper Base INT8 ONNX (~75 MB, MIT, mobile-eligible).
    WhisperBaseInt8Onnx,
    /// Whisper Large v3 Turbo Q4 (~724 MB, MIT, desktop-only / gated off mobile).
    WhisperLargeV3TurboQ4DesktopOnly,
    /// WeSpeaker VoxCeleb ResNet34 INT8 (~7 MB, Apache-2.0, mobile-eligible).
    WeSpeakerVoxCelebResNet34Int8,
}

/// Verified manifest entry for an offline ONNX model artifact managed sequentially.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelManifestEntry {
    /// Stable unique model identifier.
    pub model_id: String,
    /// Human-readable model name.
    pub display_name: String,
    /// Weight quantization format.
    pub quantization: QuantizationKind,
    /// Exact SPDX license identifier validated by `SpdxModelLicenseFirewall`.
    pub license_spdx: String,
    /// Estimated peak RAM footprint in MiB (`>= 1`).
    pub footprint_mb: u32,
    /// Approximate on-disk artifact size in KiB.
    pub artifact_size_kb: u32,
    /// When `true`, loading is blocked on `DeviceTier::Mobile128Mb`.
    pub desktop_only: bool,
    /// Expected lowercase 64-char SHA-256 hex digest of the ONNX weights.
    pub sha256_hex: String,
    /// Ordered preferred execution providers.
    pub preferred_providers: Vec<ExecutionProvider>,
}

impl Milestone7SttModel {
    /// Returns all verified Milestone 7 STT & speaker diarization models.
    #[must_use]
    pub const fn all() -> [Self; 5] {
        [
            Self::MoonshineTinyOnnx,
            Self::WhisperTinyInt8Onnx,
            Self::WhisperBaseInt8Onnx,
            Self::WhisperLargeV3TurboQ4DesktopOnly,
            Self::WeSpeakerVoxCelebResNet34Int8,
        ]
    }

    /// Returns the stable catalog identifier for this model.
    #[must_use]
    pub const fn model_id(self) -> &'static str {
        match self {
            Self::MoonshineTinyOnnx => "moonshine_tiny_onnx",
            Self::WhisperTinyInt8Onnx => "whisper_tiny_int8_onnx",
            Self::WhisperBaseInt8Onnx => "whisper_base_int8_onnx",
            Self::WhisperLargeV3TurboQ4DesktopOnly => "whisper_large_v3_turbo_q4_desktop",
            Self::WeSpeakerVoxCelebResNet34Int8 => "wespeaker_voxceleb_resnet34_int8",
        }
    }

    /// Returns the verified SPDX license identifier for this model.
    #[must_use]
    pub const fn license_spdx(self) -> &'static str {
        match self { Self::WeSpeakerVoxCelebResNet34Int8 => "Apache-2.0", _ => "MIT" }
    }

    /// Returns the estimated peak RAM footprint in MiB.
    #[must_use]
    pub const fn footprint_mb(self) -> u32 {
        match self {
            Self::MoonshineTinyOnnx => 50,
            Self::WhisperTinyInt8Onnx => 35,
            Self::WhisperBaseInt8Onnx => 75,
            Self::WhisperLargeV3TurboQ4DesktopOnly => 724,
            Self::WeSpeakerVoxCelebResNet34Int8 => 7,
        }
    }

    /// Returns `true` if this model is gated off mobile `128 MiB` devices.
    #[must_use]
    pub const fn is_desktop_only(self) -> bool {
        matches!(self, Self::WhisperLargeV3TurboQ4DesktopOnly)
    }

    /// Builds a `ModelManifestEntry` paired with its expected SHA-256 weight digest.
    #[must_use]
    pub fn manifest_entry(self, sha256_hex: impl Into<String>) -> ModelManifestEntry {
        let (display_name, quantization) = match self {
            Self::MoonshineTinyOnnx => ("Moonshine Tiny ONNX", QuantizationKind::Int8),
            Self::WhisperTinyInt8Onnx => ("Whisper Tiny INT8 ONNX", QuantizationKind::Int8),
            Self::WhisperBaseInt8Onnx => ("Whisper Base INT8 ONNX", QuantizationKind::Int8),
            Self::WhisperLargeV3TurboQ4DesktopOnly => ("Whisper Large v3 Turbo Q4 (Desktop Only)", QuantizationKind::Int4),
            Self::WeSpeakerVoxCelebResNet34Int8 => ("WeSpeaker VoxCeleb ResNet34 INT8", QuantizationKind::Int8),
        };
        let footprint_mb = self.footprint_mb();
        ModelManifestEntry {
            model_id: self.model_id().to_string(),
            display_name: display_name.to_string(),
            quantization,
            license_spdx: self.license_spdx().to_string(),
            footprint_mb,
            artifact_size_kb: footprint_mb * 1_024,
            desktop_only: self.is_desktop_only(),
            sha256_hex: sha256_hex.into(),
            preferred_providers: vec![ExecutionProvider::CoreMl, ExecutionProvider::Nnapi, ExecutionProvider::DirectMl, ExecutionProvider::Cpu],
        }
    }
}

/// Active session handle owned by `SequentialSessionOrchestrator`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveSequentialSession {
    /// Active model identifier.
    pub model_id: String,
    /// Selected execution provider.
    pub provider: ExecutionProvider,
    /// Reserved RAM footprint in MiB.
    pub reserved_ram_mb: u32,
    /// Model evicted immediately prior to loading this session, if any.
    pub evicted_model_id: Option<String>,
}

/// Single-session sequential ONNX orchestrator enforcing at most **1 active session**
/// at any instant under a strict RAM ceiling (`128 MiB` on mobile).
#[derive(Debug)]
pub struct SequentialSessionOrchestrator {
    device_tier: DeviceTier,
    ram_ceiling_mb: u32,
    catalog: BTreeMap<String, ModelManifestEntry>,
    active_session: Option<ActiveSequentialSession>,
    eviction_history: Vec<String>,
}

impl SequentialSessionOrchestrator {
    /// Creates a mobile orchestrator strictly capped at `MOBILE_RAM_CEILING_MB` (`128 MiB`).
    #[must_use]
    pub fn new_mobile() -> Self {
        Self { device_tier: DeviceTier::Mobile128Mb, ram_ceiling_mb: MOBILE_RAM_CEILING_MB, catalog: BTreeMap::new(), active_session: None, eviction_history: Vec::new() }
    }

    /// Creates a desktop orchestrator with the specified peak RAM ceiling in MiB.
    pub fn new_desktop(ram_ceiling_mb: u32) -> OfflineAiResult<Self> {
        if ram_ceiling_mb == 0 { return Err(inv("ram_ceiling_mb must be greater than zero")); }
        Ok(Self { device_tier: DeviceTier::Desktop, ram_ceiling_mb, catalog: BTreeMap::new(), active_session: None, eviction_history: Vec::new() })
    }

    /// Validates SPDX license, SHA-256 format, and metadata before registering a manifest entry.
    pub fn register_manifest(&mut self, entry: ModelManifestEntry) -> OfflineAiResult<()> {
        if entry.model_id.trim().is_empty() { return Err(inv("model_id must not be empty")); }
        SpdxModelLicenseFirewall::validate(&entry.model_id, &entry.license_spdx)?;
        if entry.sha256_hex.len() != 64 || !entry.sha256_hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(inv(format!("invalid sha256_hex for model `{}`", entry.model_id)));
        }
        if entry.footprint_mb == 0 { return Err(inv("footprint_mb must be greater than zero")); }
        self.catalog.insert(entry.model_id.clone(), entry);
        Ok(())
    }

    /// Verifies raw ONNX weight bytes against the registered SHA-256 manifest digest (fail-closed).
    pub fn verify_weights(&self, model_id: &str, weight_bytes: &[u8]) -> OfflineAiResult<()> {
        let entry = self.catalog.get(model_id).ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))?;
        let actual = sha256_hex(weight_bytes);
        if !actual.eq_ignore_ascii_case(&entry.sha256_hex) {
            return Err(OfflineAiError::IntegrityMismatch { model_id: model_id.to_string(), expected: entry.sha256_hex.clone(), actual });
        }
        Ok(())
    }

    /// Verifies device tier, RAM ceiling, and SHA-256 digest, evicting any prior active
    /// session before activating `model_id` so at most one ONNX session is ever resident.
    pub fn load_session(
        &mut self,
        model_id: &str,
        weight_bytes: &[u8],
        available_providers: &[ExecutionProvider],
    ) -> OfflineAiResult<ActiveSequentialSession> {
        let entry = self.catalog.get(model_id).ok_or_else(|| OfflineAiError::ModelNotRegistered(model_id.to_string()))?.clone();
        SpdxModelLicenseFirewall::validate(&entry.model_id, &entry.license_spdx)?;
        if (self.device_tier == DeviceTier::Mobile128Mb && entry.desktop_only) || entry.footprint_mb > self.ram_ceiling_mb {
            return Err(OfflineAiError::MemoryBudgetExceeded { model_id: entry.model_id, required_mb: entry.footprint_mb, limit_mb: self.ram_ceiling_mb });
        }
        self.verify_weights(model_id, weight_bytes)?;

        let evicted_model_id = self.active_session.take().map(|prev| {
            self.eviction_history.push(prev.model_id.clone());
            prev.model_id
        });
        let provider = entry.preferred_providers.iter().copied().find(|p| available_providers.contains(p)).unwrap_or(ExecutionProvider::Cpu);
        let session = ActiveSequentialSession { model_id: entry.model_id, provider, reserved_ram_mb: entry.footprint_mb, evicted_model_id };
        self.active_session = Some(session.clone());
        Ok(session)
    }

    /// Unloads the active session (if any) and returns its evicted model ID.
    pub fn unload_active(&mut self) -> Option<String> {
        self.active_session.take().map(|s| { self.eviction_history.push(s.model_id.clone()); s.model_id })
    }

    /// Returns the currently active session, if any.
    #[must_use]
    pub const fn active_session(&self) -> Option<&ActiveSequentialSession> { self.active_session.as_ref() }

    /// Returns the count of currently active sessions (`0` or `1`).
    #[must_use]
    pub const fn active_session_count(&self) -> usize { if self.active_session.is_some() { 1 } else { 0 } }

    /// Returns RAM in MiB reserved by the currently active session (`0` if idle).
    #[must_use]
    pub const fn active_ram_mb(&self) -> u32 { match &self.active_session { Some(s) => s.reserved_ram_mb, None => 0 } }

    /// Returns the configured RAM ceiling in MiB.
    #[must_use]
    pub const fn ram_ceiling_mb(&self) -> u32 { self.ram_ceiling_mb }

    /// Returns the configured device tier.
    #[must_use]
    pub const fn device_tier(&self) -> DeviceTier { self.device_tier }

    /// Returns the ordered log of evicted model IDs.
    #[must_use]
    pub fn eviction_history(&self) -> &[String] { &self.eviction_history }

    /// Returns `true` if `model_id` is registered in the catalog.
    #[must_use]
    pub fn is_registered(&self, model_id: &str) -> bool { self.catalog.contains_key(model_id) }
}

/// Speech segment paired with its WeSpeaker 256-dim speaker embedding vector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeakerEmbeddingSegment {
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds (`> start_ms`).
    pub end_ms: u64,
    /// Speaker embedding vector (256-dim for WeSpeaker ResNet34).
    pub embedding: Vec<f32>,
}

/// Configuration for pure-Rust L2-normalized cosine Agglomerative Hierarchical Clustering (AHC).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AhcDiarizationConfig {
    /// Expected embedding dimensionality (default `256`).
    pub expected_dim: usize,
    /// Maximum average-linkage cosine distance (`1.0 - cosine_sim`, in `[0.0, 2.0]`) to merge.
    pub cosine_distance_threshold: f32,
    /// Minimum number of speaker clusters to retain (`>= 1`).
    pub min_speakers: usize,
    /// Optional upper bound on speaker clusters (`>= min_speakers`).
    pub max_speakers: Option<usize>,
}

impl Default for AhcDiarizationConfig {
    fn default() -> Self {
        Self { expected_dim: WESPEAKER_EMBEDDING_DIM, cosine_distance_threshold: 0.35, min_speakers: 1, max_speakers: None }
    }
}

/// Speaker-labeled segment produced by `cluster_speaker_embeddings_ahc`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AhcLabeledSegment {
    /// Deterministic human-readable speaker label (`"Speaker 1"`, `"Speaker 2"`, ...).
    pub speaker: String,
    /// Zero-based speaker index ordered by first appearance.
    pub speaker_index: usize,
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
}

/// Clusters WeSpeaker speaker embeddings using L2-normalized average-linkage (UPGMA)
/// cosine Agglomerative Hierarchical Clustering and assigns deterministic speaker labels.
pub fn cluster_speaker_embeddings_ahc(
    segments: &[SpeakerEmbeddingSegment],
    config: &AhcDiarizationConfig,
) -> OfflineAiResult<Vec<AhcLabeledSegment>> {
    if config.expected_dim == 0 || config.min_speakers == 0 {
        return Err(inv("expected_dim and min_speakers must be >= 1"));
    }
    if !config.cosine_distance_threshold.is_finite() || !(0.0..=2.0).contains(&config.cosine_distance_threshold) {
        return Err(inv("cosine_distance_threshold must be finite and in [0.0, 2.0]"));
    }
    if config.max_speakers.is_some_and(|m| m < config.min_speakers) {
        return Err(inv("max_speakers must be >= min_speakers"));
    }
    if segments.is_empty() { return Ok(Vec::new()); }
    if segments.len() > 2_048 {
        return Err(inv("AHC diarization exceeds 2048-segment safety cap"));
    }

    let mut normalized = Vec::with_capacity(segments.len());
    for (idx, seg) in segments.iter().enumerate() {
        if seg.end_ms <= seg.start_ms {
            return Err(inv(format!("segment {idx} has invalid timestamps ({}..{})", seg.start_ms, seg.end_ms)));
        }
        if seg.embedding.len() != config.expected_dim {
            return Err(inv(format!("segment {idx} embedding dimension mismatch: expected {}, got {}", config.expected_dim, seg.embedding.len())));
        }
        normalized.push(l2_normalize(&seg.embedding, idx)?);
    }

    let n = normalized.len();
    let mut dist = vec![vec![0.0f32; n]; n];
    for i in 0..n {
        for j in (i + 1)..n {
            let dot: f32 = normalized[i].iter().zip(&normalized[j]).map(|(a, b)| a * b).sum();
            let d = (1.0 - dot.clamp(-1.0, 1.0)).clamp(0.0, 2.0);
            dist[i][j] = d;
            dist[j][i] = d;
        }
    }

    let mut clusters: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
    while clusters.len() > config.min_speakers {
        let mut best_pair: Option<(usize, usize, f32)> = None;
        for i in 0..clusters.len() {
            for j in (i + 1)..clusters.len() {
                let avg = average_linkage_distance(&clusters[i], &clusters[j], &dist);
                if best_pair.is_none_or(|(_, _, cur)| avg < cur) { best_pair = Some((i, j, avg)); }
            }
        }
        let Some((i, j, best_dist)) = best_pair else { break };
        let force_merge = config.max_speakers.is_some_and(|max_k| clusters.len() > max_k);
        if best_dist <= config.cosine_distance_threshold || force_merge {
            let right = clusters.remove(j);
            clusters[i].extend(right);
        } else {
            break;
        }
    }

    let mut raw_cluster_of = vec![0usize; n];
    for (cluster_id, members) in clusters.iter().enumerate() {
        for &seg_idx in members { raw_cluster_of[seg_idx] = cluster_id; }
    }

    let (mut remap, mut next_speaker, mut out) = (BTreeMap::new(), 0usize, Vec::with_capacity(n));
    for (idx, seg) in segments.iter().enumerate() {
        let speaker_index = *remap.entry(raw_cluster_of[idx]).or_insert_with(|| {
            let assigned = next_speaker;
            next_speaker += 1;
            assigned
        });
        out.push(AhcLabeledSegment { speaker: format!("Speaker {}", speaker_index + 1), speaker_index, start_ms: seg.start_ms, end_ms: seg.end_ms });
    }
    Ok(out)
}

fn inv(msg: impl Into<String>) -> OfflineAiError { OfflineAiError::InvalidArgument(msg.into()) }

fn l2_normalize(vec: &[f32], seg_idx: usize) -> OfflineAiResult<Vec<f32>> {
    let mut norm_sq = 0.0f64;
    for &v in vec {
        if !v.is_finite() { return Err(inv(format!("segment {seg_idx} embedding contains non-finite value"))); }
        norm_sq += f64::from(v) * f64::from(v);
    }
    let norm = norm_sq.sqrt();
    if norm <= 1e-8 { return Err(inv(format!("segment {seg_idx} embedding has near-zero L2 norm"))); }
    Ok(vec.iter().map(|&v| (f64::from(v) / norm) as f32).collect())
}

fn average_linkage_distance(a: &[usize], b: &[usize], dist: &[Vec<f32>]) -> f32 {
    let mut sum = 0.0f64;
    for &i in a { for &j in b { sum += f64::from(dist[i][j]); } }
    (sum / (a.len() * b.len()) as f64) as f32
}
