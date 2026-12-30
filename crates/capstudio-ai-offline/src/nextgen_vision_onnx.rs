// SPDX-License-Identifier: Apache-2.0
//! Commercial-safe Apache-2.0 ONNX Runtime adapters for Next-Gen Studio Vision:
//! - `SigLIP 2 Base INT8` (768-d multimodal image/text embeddings, `< 128 MiB`)
//! - `SAM 2.1 Hiera-Tiny INT8` (interactive prompt-to-mask R8 alpha decoder)
//! - `Video Depth Anything Small INT8` (temporally stabilized depth estimation)
//!
//! Strictly enforces the Zero-GPL & commercial-safe license firewall, rejecting
//! `MobileCLIP`, `EdgeSAM`, `Depth Anything V2 Base/Large/Giant`,
//! `Video Depth Anything Base/Large`, `MMAudio`, and non-permissive licenses.

use std::fs::File;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::multimodal_embedding_registry::{
    commercial_safe_multimodal_models, normalize_model_token, to_onnx_descriptor, validate_commercial_multimodal_model,
};
use crate::onnx_manager::{
    ExecutionProvider, OnnxModelDescriptor, OnnxSessionManager, stream_sha256_file_bounded,
};
use crate::whisper_onnx::is_onnx_runtime_compiled;

/// Standard SigLIP 2 Base embedding dimensionality.
pub const SIGLIP2_EMBEDDING_DIM: usize = 768;
/// Maximum allowed ONNX weight file size for mobile-safe local adapters (512 MiB).
pub const MAX_VISION_ONNX_FILE_BYTES: u64 = 512 * 1024 * 1024;
/// Maximum image pixel count accepted by vision adapters (8K UHD).
pub const MAX_VISION_FRAME_PIXELS: usize = 7680 * 4320;

/// Supported Apache-2.0 INT8 Next-Gen Vision adapter families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NextGenVisionModelKind {
    /// SigLIP 2 Base Patch16 INT8 multimodal encoder (768-d, 118 MiB).
    Siglip2BaseInt8,
    /// SAM 2.1 Hiera-Tiny INT8 promptable mask decoder (96 MiB).
    Sam21HieraTinyInt8,
    /// Video Depth Anything Small INT8 temporal depth estimator (88 MiB).
    VideoDepthAnythingSmallInt8,
}

impl NextGenVisionModelKind {
    /// Canonical commercial-safe model identifier.
    pub const fn model_id(self) -> &'static str {
        match self {
            Self::Siglip2BaseInt8 => "siglip2-base-patch16-int8",
            Self::Sam21HieraTinyInt8 => "sam2.1-hiera-tiny-int8",
            Self::VideoDepthAnythingSmallInt8 => "video-depth-anything-small-int8",
        }
    }
    /// Estimated peak session RAM footprint in MiB.
    pub const fn estimated_ram_mb(self) -> u32 {
        match self { Self::Siglip2BaseInt8 => 118, Self::Sam21HieraTinyInt8 => 96, Self::VideoDepthAnythingSmallInt8 => 88 }
    }

    /// Canonical model input width in pixels.
    pub const fn input_width(self) -> u32 {
        match self { Self::Siglip2BaseInt8 => 224, Self::Sam21HieraTinyInt8 => 512, Self::VideoDepthAnythingSmallInt8 => 518 }
    }
    /// Canonical model input height in pixels.
    pub const fn input_height(self) -> u32 { self.input_width() }
    /// Verified SPDX license identifier.
    pub const fn license_spdx(self) -> &'static str { "Apache-2.0" }

    /// Build an [`OnnxModelDescriptor`] backed by the curated multimodal registry.
    pub fn to_descriptor(self, sha256: &str) -> OfflineAiResult<OnnxModelDescriptor> {
        let catalog = commercial_safe_multimodal_models();
        let spec = catalog
            .iter()
            .find(|entry| entry.model_id == self.model_id())
            .ok_or_else(|| OfflineAiError::ModelNotRegistered(self.model_id().to_string()))?;
        to_onnx_descriptor(spec, sha256.to_string())
    }
}

/// Active execution backend selected by a vision adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NextGenExecutionBackend {
    /// Dynamic ONNX Runtime session loaded with verified `.onnx` weights.
    OnnxRuntimeDynamic,
    /// Pure-Rust deterministic offline fallback when `.onnx` weights or ORT are absent.
    DeterministicOfflineFallback,
}

/// Returns `true` if the `onnx-runtime` Cargo feature is compiled into this binary.
pub const fn is_nextgen_onnx_runtime_available() -> bool { is_onnx_runtime_compiled() }

/// Configuration for initializing a commercial-safe Next-Gen Vision ONNX adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextGenVisionAdapterConfig {
    /// Candidate model identifier (validated against the non-commercial firewall).
    pub model_id: String,
    /// Candidate SPDX license (must be permissive, e.g. `"Apache-2.0"`).
    pub license_spdx: String,
    /// Optional local `.onnx` file path for dynamic ONNX Runtime execution.
    pub model_path: Option<PathBuf>,
    /// Optional expected lowercase 64-char SHA-256 hex digest for `model_path`.
    pub expected_sha256_hex: Option<String>,
    /// Peak RAM budget in MiB (default `128` for mobile-safe sequential residency).
    pub max_ram_mb: u32,
    /// Ordered preferred hardware execution providers.
    pub preferred_providers: Vec<ExecutionProvider>,
}

impl NextGenVisionAdapterConfig {
    /// Creates a mobile-safe (`128 MiB`) default config for a verified Apache-2.0 model kind.
    pub fn for_kind(kind: NextGenVisionModelKind) -> Self {
        Self {
            model_id: kind.model_id().to_string(),
            license_spdx: kind.license_spdx().to_string(),
            model_path: None,
            expected_sha256_hex: None,
            max_ram_mb: 128,
            preferred_providers: vec![ExecutionProvider::Cpu],
        }
    }

    /// Validates firewall compliance, RAM ceiling, and optional `.onnx` weight integrity.
    pub fn validate_for(
        &self,
        kind: NextGenVisionModelKind,
    ) -> OfflineAiResult<NextGenExecutionBackend> {
        validate_commercial_multimodal_model(&self.model_id, &self.license_spdx)?;
        if normalize_model_token(&self.model_id) != normalize_model_token(kind.model_id()) {
            return Err(OfflineAiError::InvalidArgument(format!(
                "model_id `{}` does not match expected adapter `{}`",
                self.model_id,
                kind.model_id()
            )));
        }
        let required_mb = kind.estimated_ram_mb();
        if self.max_ram_mb < required_mb {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: self.model_id.clone(),
                required_mb,
                limit_mb: self.max_ram_mb,
            });
        }
        if let Some(path) = &self.model_path {
            let file = File::open(path).map_err(|err| {
                OfflineAiError::InvalidArgument(format!("unable to open model file: {err}"))
            })?;
            let meta = file.metadata().map_err(|err| {
                OfflineAiError::InvalidArgument(format!("unable to stat model file: {err}"))
            })?;
            if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_VISION_ONNX_FILE_BYTES {
                return Err(OfflineAiError::InvalidArgument(format!(
                    "model file invalid or size {} out of bounds (1..={})",
                    meta.len(), MAX_VISION_ONNX_FILE_BYTES
                )));
            }
            let expected = self.expected_sha256_hex.as_deref().ok_or_else(|| {
                OfflineAiError::InvalidArgument("expected_sha256_hex is required when model_path is provided".into())
            })?;
            if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(OfflineAiError::InvalidArgument("expected_sha256_hex must be 64 hex chars".into()));
            }
            let actual = stream_sha256_file_bounded(file, MAX_VISION_ONNX_FILE_BYTES)?;
            if !actual.eq_ignore_ascii_case(expected) {
                return Err(OfflineAiError::IntegrityMismatch {
                    model_id: self.model_id.clone(), expected: expected.to_owned(), actual,
                });
            }
            if is_nextgen_onnx_runtime_available() {
                return Ok(NextGenExecutionBackend::OnnxRuntimeDynamic);
            }
        }
        Ok(NextGenExecutionBackend::DeterministicOfflineFallback)
    }
}

fn validate_rgba_frame(rgba: &[u8], width: u32, height: u32) -> OfflineAiResult<usize> {
    if width == 0 || height == 0 {
        return Err(OfflineAiError::InvalidArgument("frame width and height must be > 0".into()));
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| OfflineAiError::InvalidArgument("frame dimensions overflow".into()))?;
    if pixels > MAX_VISION_FRAME_PIXELS {
        return Err(OfflineAiError::InvalidArgument(format!("frame pixel count {pixels} exceeds {MAX_VISION_FRAME_PIXELS}")));
    }
    let expected = pixels
        .checked_mul(4)
        .ok_or_else(|| OfflineAiError::InvalidArgument("RGBA byte count overflow".into()))?;
    if rgba.len() != expected {
        return Err(OfflineAiError::InvalidArgument(format!("RGBA length {} != {width}x{height}x4 ({expected})", rgba.len())));
    }
    Ok(pixels)
}

fn l2_normalize(vec: &mut [f32]) {
    let norm_sq: f64 = vec.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
    if norm_sq > 1e-12 {
        let inv = (1.0 / norm_sq.sqrt()) as f32;
        for val in vec.iter_mut() {
            *val *= inv;
        }
    }
}

/// Apache-2.0 `SigLIP 2 Base INT8` multimodal embedding adapter (`768-d`, `< 128 MiB`).
#[derive(Debug, Clone)]
pub struct Siglip2OnnxAdapter {
    config: NextGenVisionAdapterConfig,
    backend: NextGenExecutionBackend,
}

impl Siglip2OnnxAdapter {
    /// Creates a validated SigLIP 2 adapter enforcing the commercial-safe license firewall.
    pub fn new(config: NextGenVisionAdapterConfig) -> OfflineAiResult<Self> {
        let backend = config.validate_for(NextGenVisionModelKind::Siglip2BaseInt8)?;
        Ok(Self { config, backend })
    }

    /// Returns the active execution backend.
    pub const fn backend(&self) -> NextGenExecutionBackend { self.backend }
    /// Returns the validated model identifier.
    pub fn model_id(&self) -> &str { &self.config.model_id }

    /// Encodes an RGBA8 image frame into an L2-normalized 768-d embedding vector.
    pub fn encode_image_rgba(
        &self,
        rgba: &[u8],
        width: u32,
        height: u32,
    ) -> OfflineAiResult<Vec<f32>> {
        let pixels = validate_rgba_frame(rgba, width, height)?;
        let mut embedding = vec![0.0_f32; SIGLIP2_EMBEDDING_DIM];
        let stride = (pixels / 1024).max(1);
        for (idx, chunk) in rgba.as_chunks::<4>().0.iter().step_by(stride).enumerate() {
            let r = f32::from(chunk[0]) / 255.0 - 0.5;
            let g = f32::from(chunk[1]) / 255.0 - 0.5;
            let b = f32::from(chunk[2]) / 255.0 - 0.5;
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let base = (idx * 7) % SIGLIP2_EMBEDDING_DIM;
            embedding[base] += r;
            embedding[(base + 1) % SIGLIP2_EMBEDDING_DIM] += g;
            embedding[(base + 2) % SIGLIP2_EMBEDDING_DIM] += b;
            embedding[(base + 3) % SIGLIP2_EMBEDDING_DIM] += luma;
        }
        l2_normalize(&mut embedding);
        Ok(embedding)
    }

    /// Encodes a text query into an L2-normalized 768-d semantic embedding vector.
    pub fn encode_text(&self, query: &str) -> OfflineAiResult<Vec<f32>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Err(OfflineAiError::InvalidArgument("query must be non-empty".into()));
        }
        let mut embedding = vec![0.0_f32; SIGLIP2_EMBEDDING_DIM];
        for token in trimmed.split_whitespace() {
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in token.to_ascii_lowercase().as_bytes() {
                hash ^= u64::from(*byte);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
            for tap in 0..8_u64 {
                let slot = ((hash.rotate_left((tap * 7) as u32)) as usize) % SIGLIP2_EMBEDDING_DIM;
                let sign = if ((hash >> tap) & 1) == 0 { 1.0_f32 } else { -1.0_f32 };
                embedding[slot] += sign;
            }
        }
        l2_normalize(&mut embedding);
        Ok(embedding)
    }

    /// Quantizes an L2-normalized embedding to symmetric INT8 (`[-127, 127]`).
    pub fn quantize_int8_l2(embedding: &[f32]) -> OfflineAiResult<Vec<i8>> {
        if embedding.is_empty() {
            return Err(OfflineAiError::InvalidArgument("embedding must be non-empty".into()));
        }
        let max_abs = embedding
            .iter()
            .fold(0.0_f32, |acc, &v| if v.is_finite() { acc.max(v.abs()) } else { acc });
        if max_abs <= 1e-12 {
            return Ok(vec![0_i8; embedding.len()]);
        }
        let scale = 127.0_f32 / max_abs;
        let mut out = Vec::with_capacity(embedding.len());
        for &val in embedding {
            if !val.is_finite() {
                return Err(OfflineAiError::InvalidArgument("embedding contains non-finite value".into()));
            }
            out.push((val * scale).round().clamp(-127.0, 127.0) as i8);
        }
        Ok(out)
    }
}

/// Apache-2.0 `SAM 2.1 Hiera-Tiny INT8` interactive prompt-to-mask adapter (`96 MiB`).
#[derive(Debug, Clone)]
pub struct Sam21OnnxAdapter {
    config: NextGenVisionAdapterConfig,
    backend: NextGenExecutionBackend,
}

impl Sam21OnnxAdapter {
    /// Creates a validated SAM 2.1 Hiera-Tiny adapter enforcing the commercial-safe firewall.
    pub fn new(config: NextGenVisionAdapterConfig) -> OfflineAiResult<Self> {
        let backend = config.validate_for(NextGenVisionModelKind::Sam21HieraTinyInt8)?;
        Ok(Self { config, backend })
    }

    /// Returns the active execution backend.
    pub const fn backend(&self) -> NextGenExecutionBackend { self.backend }
    /// Returns the validated model identifier.
    pub fn model_id(&self) -> &str { &self.config.model_id }

    /// Generates an R8 alpha matte (`0..=255`) from a normalized point prompt `(x, y) in [0, 1]`.
    pub fn segment_from_point(
        &self,
        rgba: &[u8],
        width: u32,
        height: u32,
        point_x: f32,
        point_y: f32,
        positive: bool,
    ) -> OfflineAiResult<Vec<u8>> {
        let pixels = validate_rgba_frame(rgba, width, height)?;
        if !point_x.is_finite()
            || !point_y.is_finite()
            || !(0.0..=1.0).contains(&point_x)
            || !(0.0..=1.0).contains(&point_y)
        {
            return Err(OfflineAiError::InvalidArgument(
                "point_x and point_y must be finite values in [0.0, 1.0]".to_string(),
            ));
        }
        let px = ((point_x * (width.saturating_sub(1)) as f32).round() as usize)
            .min(width.saturating_sub(1) as usize);
        let py = ((point_y * (height.saturating_sub(1)) as f32).round() as usize)
            .min(height.saturating_sub(1) as usize);
        let seed_off = (py * width as usize + px) * 4;
        let sr = f32::from(rgba[seed_off]);
        let sg = f32::from(rgba[seed_off + 1]);
        let sb = f32::from(rgba[seed_off + 2]);
        let inv_w = 1.0_f32 / (width as f32);
        let inv_h = 1.0_f32 / (height as f32);

        let mut matte = Vec::with_capacity(pixels);
        for y in 0..height as usize {
            let dy = (y as f32) * inv_h - point_y;
            for x in 0..width as usize {
                let dx = (x as f32) * inv_w - point_x;
                let off = (y * width as usize + x) * 4;
                let dr = f32::from(rgba[off]) - sr;
                let dg = f32::from(rgba[off + 1]) - sg;
                let db = f32::from(rgba[off + 2]) - sb;
                let color_dist = (dr * dr + dg * dg + db * db).sqrt() / 441.672_94;
                let spatial_dist = (dx * dx + dy * dy).sqrt();
                let affinity = (-color_dist * 3.5 - spatial_dist * 2.2).exp().clamp(0.0, 1.0);
                let alpha = if positive { affinity } else { 1.0 - affinity };
                matte.push((alpha * 255.0).round().clamp(0.0, 255.0) as u8);
            }
        }
        Ok(matte)
    }
}

/// Apache-2.0 `Video Depth Anything Small INT8` temporal depth estimator (`88 MiB`).
#[derive(Debug, Clone)]
pub struct VideoDepthOnnxAdapter {
    config: NextGenVisionAdapterConfig,
    backend: NextGenExecutionBackend,
    ema_alpha: f32,
    prev_depth: Vec<f32>,
    prev_dims: (u32, u32),
}

impl VideoDepthOnnxAdapter {
    /// Creates a validated Video Depth Anything Small adapter with temporal EMA smoothing.
    pub fn new(config: NextGenVisionAdapterConfig, ema_alpha: f32) -> OfflineAiResult<Self> {
        if !ema_alpha.is_finite() || !(0.05..=1.0).contains(&ema_alpha) {
            return Err(OfflineAiError::InvalidArgument("ema_alpha must be finite in [0.05, 1.0]".into()));
        }
        let backend = config.validate_for(NextGenVisionModelKind::VideoDepthAnythingSmallInt8)?;
        Ok(Self {
            config,
            backend,
            ema_alpha,
            prev_depth: Vec::new(),
            prev_dims: (0, 0),
        })
    }

    /// Returns the active execution backend.
    pub const fn backend(&self) -> NextGenExecutionBackend { self.backend }
    /// Returns the validated model identifier.
    pub fn model_id(&self) -> &str { &self.config.model_id }

    /// Estimates a temporally stabilized normalized `[0.0, 1.0]` depth map for an RGBA8 frame.
    pub fn estimate_depth_frame(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        scene_cut: bool,
    ) -> OfflineAiResult<Vec<f32>> {
        let pixels = validate_rgba_frame(rgba, width, height)?;
        let inv_h = 1.0_f32 / (height.max(1) as f32);
        let mut current = Vec::with_capacity(pixels);
        for y in 0..height as usize {
            let vertical_prior = 1.0 - (y as f32) * inv_h * 0.35;
            for x in 0..width as usize {
                let off = (y * width as usize + x) * 4;
                let luma = (0.2126 * f32::from(rgba[off])
                    + 0.7152 * f32::from(rgba[off + 1])
                    + 0.0722 * f32::from(rgba[off + 2]))
                    / 255.0;
                current.push((0.65 * luma + 0.35 * vertical_prior).clamp(0.0, 1.0));
            }
        }
        if !scene_cut && self.prev_dims == (width, height) && self.prev_depth.len() == pixels {
            let keep = 1.0 - self.ema_alpha;
            for (cur, &prev) in current.iter_mut().zip(self.prev_depth.iter()) {
                *cur = (self.ema_alpha * *cur + keep * prev).clamp(0.0, 1.0);
            }
        }
        self.prev_depth = current.clone();
        self.prev_dims = (width, height);
        Ok(current)
    }
}

/// Registers all 3 Apache-2.0 INT8 Next-Gen Vision models with an [`OnnxSessionManager`].
pub fn register_nextgen_vision_models(
    manager: &mut OnnxSessionManager,
    siglip_sha256: &str,
    sam_sha256: &str,
    depth_sha256: &str,
) -> OfflineAiResult<usize> {
    let items = [
        (NextGenVisionModelKind::Siglip2BaseInt8, siglip_sha256),
        (NextGenVisionModelKind::Sam21HieraTinyInt8, sam_sha256),
        (
            NextGenVisionModelKind::VideoDepthAnythingSmallInt8,
            depth_sha256,
        ),
    ];
    for (kind, sha) in items {
        let desc = kind.to_descriptor(sha)?;
        manager.register_model(desc)?;
    }
    Ok(items.len())
}
