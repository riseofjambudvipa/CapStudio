// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Milestone 7 Apache-2.0 vision model catalog, 9:16 smart auto-reframe tracker
//! (1-Euro adaptive low-pass filter + deadzone hysteresis + shot-boundary snap),
//! and 60fps portrait alpha-matte feathering.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::onnx_manager::{ExecutionProvider, QuantizationKind};
use crate::stt_diarization::{ModelManifestEntry, SequentialSessionOrchestrator};

/// Verified Apache-2.0 on-device vision models for 9:16 auto-reframe and portrait matting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Milestone7VisionModel {
    /// MediaPipe BlazeFace INT8 face detector (~1.5 MB, Apache-2.0).
    MediaPipeBlazeFaceInt8,
    /// MoveNet Lightning pose estimator (~9.4 MB, Apache-2.0).
    MoveNetLightning,
    /// MediaPipe Selfie Segmentation portrait matte (~454 KB, Apache-2.0).
    MediaPipeSelfieSegmentation,
}

impl Milestone7VisionModel {
    /// Returns all verified Milestone 7 vision models.
    #[must_use]
    pub const fn all() -> [Self; 3] {
        [
            Self::MediaPipeBlazeFaceInt8,
            Self::MoveNetLightning,
            Self::MediaPipeSelfieSegmentation,
        ]
    }

    /// Returns the stable catalog identifier for this vision model.
    #[must_use]
    pub const fn model_id(self) -> &'static str {
        match self {
            Self::MediaPipeBlazeFaceInt8 => "mediapipe_blazeface_int8",
            Self::MoveNetLightning => "movenet_lightning",
            Self::MediaPipeSelfieSegmentation => "mediapipe_selfie_segmentation",
        }
    }

    /// Returns the verified SPDX license identifier (`Apache-2.0`).
    #[must_use]
    pub const fn license_spdx(self) -> &'static str {
        "Apache-2.0"
    }

    /// Returns the approximate on-disk artifact size in KiB.
    #[must_use]
    pub const fn artifact_size_kb(self) -> u32 {
        match self {
            Self::MediaPipeBlazeFaceInt8 => 1_536,
            Self::MoveNetLightning => 9_626,
            Self::MediaPipeSelfieSegmentation => 454,
        }
    }

    /// Returns the conservative peak RAM reservation in MiB (`>= 1`).
    #[must_use]
    pub const fn footprint_mb(self) -> u32 {
        match self {
            Self::MediaPipeBlazeFaceInt8 => 2,
            Self::MoveNetLightning => 10,
            Self::MediaPipeSelfieSegmentation => 1,
        }
    }

    /// Builds a `ModelManifestEntry` paired with its expected SHA-256 weight digest.
    #[must_use]
    pub fn manifest_entry(self, sha256_hex: impl Into<String>) -> ModelManifestEntry {
        let display_name = match self {
            Self::MediaPipeBlazeFaceInt8 => "MediaPipe BlazeFace INT8",
            Self::MoveNetLightning => "MoveNet Lightning",
            Self::MediaPipeSelfieSegmentation => "MediaPipe Selfie Segmentation",
        };
        ModelManifestEntry {
            model_id: self.model_id().to_string(),
            display_name: display_name.to_string(),
            quantization: QuantizationKind::Int8,
            license_spdx: self.license_spdx().to_string(),
            footprint_mb: self.footprint_mb(),
            artifact_size_kb: self.artifact_size_kb(),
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

/// Registers verified Apache-2.0 vision models with their SHA-256 digests into `orchestrator`.
pub fn register_vision_models(
    orchestrator: &mut SequentialSessionOrchestrator,
    models_with_digests: &[(Milestone7VisionModel, String)],
) -> OfflineAiResult<()> {
    for (model, digest) in models_with_digests {
        orchestrator.register_manifest(model.manifest_entry(digest.clone()))?;
    }
    Ok(())
}

/// Detected subject bounding box in source-frame pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SubjectBoundingBox {
    /// Left X coordinate in pixels (may be noisy/out-of-bounds).
    pub x: f32,
    /// Top Y coordinate in pixels (may be noisy/out-of-bounds).
    pub y: f32,
    /// Box width in pixels.
    pub width: f32,
    /// Box height in pixels.
    pub height: f32,
    /// Detection confidence in `[0.0, 1.0]`.
    pub confidence: f32,
}

impl SubjectBoundingBox {
    /// Returns the `(center_x, center_y)` of this bounding box.
    #[must_use]
    pub fn center(self) -> (f32, f32) {
        (self.x + self.width * 0.5, self.y + self.height * 0.5)
    }
}

/// Strictly in-bounds 9:16 crop rectangle in source-frame pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CropRect {
    /// Left X origin (`x + width <= frame_width`).
    pub x: u32,
    /// Top Y origin (`y + height <= frame_height`).
    pub y: u32,
    /// Crop width in pixels.
    pub width: u32,
    /// Crop height in pixels.
    pub height: u32,
}

/// Configuration for the 9:16 `AutoReframeTracker`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AutoReframeConfig {
    /// Source video frame width in pixels (e.g. `1920`).
    pub frame_width: u32,
    /// Source video frame height in pixels (e.g. `1080`).
    pub frame_height: u32,
    /// 1-Euro minimum cutoff frequency in Hz (lower = smoother when still, default `0.8`).
    pub min_cutoff_hz: f32,
    /// 1-Euro speed coefficient (higher = faster response to rapid motion, default `0.005`).
    pub beta: f32,
    /// 1-Euro derivative cutoff frequency in Hz (default `1.0`).
    pub d_cutoff_hz: f32,
    /// Deadzone hysteresis radius in pixels around the active crop center (default `14.0`).
    pub deadzone_px: f32,
    /// Normalized horizontal jump (`delta_x / frame_width`) triggering an instant shot-boundary snap (default `0.35`).
    pub shot_snap_ratio: f32,
    /// Minimum detection confidence required to update tracking (default `0.25`).
    pub min_confidence: f32,
}

impl AutoReframeConfig {
    /// Builds a default 9:16 auto-reframe configuration for `frame_width x frame_height`.
    #[must_use]
    pub const fn for_frame(frame_width: u32, frame_height: u32) -> Self {
        Self {
            frame_width,
            frame_height,
            min_cutoff_hz: 0.8,
            beta: 0.005,
            d_cutoff_hz: 1.0,
            deadzone_px: 14.0,
            shot_snap_ratio: 0.35,
            min_confidence: 0.25,
        }
    }
}

/// Stateful 1-Euro adaptive low-pass filter for scalar coordinates.
#[derive(Debug, Clone, Copy)]
struct OneEuroFilter1D {
    min_cutoff_hz: f32,
    beta: f32,
    d_cutoff_hz: f32,
    prev_x: Option<f32>,
    prev_dx: f32,
}

impl OneEuroFilter1D {
    const fn new(min_cutoff_hz: f32, beta: f32, d_cutoff_hz: f32) -> Self {
        Self {
            min_cutoff_hz,
            beta,
            d_cutoff_hz,
            prev_x: None,
            prev_dx: 0.0,
        }
    }

    fn reset(&mut self, value: f32) {
        self.prev_x = Some(value);
        self.prev_dx = 0.0;
    }

    fn filter(&mut self, x: f32, dt: f32) -> f32 {
        let Some(prev_x) = self.prev_x else {
            self.prev_x = Some(x);
            self.prev_dx = 0.0;
            return x;
        };
        let dx = (x - prev_x) / dt;
        let alpha_d = smoothing_alpha(self.d_cutoff_hz, dt);
        let dx_hat = alpha_d * dx + (1.0 - alpha_d) * self.prev_dx;
        let cutoff = self.min_cutoff_hz + self.beta * dx_hat.abs();
        let alpha = smoothing_alpha(cutoff, dt);
        let x_hat = alpha * x + (1.0 - alpha) * prev_x;
        self.prev_x = Some(x_hat);
        self.prev_dx = dx_hat;
        x_hat
    }
}

fn smoothing_alpha(cutoff_hz: f32, dt: f32) -> f32 {
    let tau = 1.0 / (2.0 * PI * cutoff_hz.max(1e-4));
    1.0 / (1.0 + tau / dt)
}

/// 9:16 smart auto-reframe tracker combining a 1-Euro adaptive low-pass filter,
/// deadzone hysteresis, and shot-boundary snap with strict in-bounds clamping.
#[derive(Debug, Clone)]
pub struct AutoReframeTracker {
    config: AutoReframeConfig,
    crop_width: u32,
    crop_height: u32,
    filter_x: OneEuroFilter1D,
    filter_y: OneEuroFilter1D,
    current_cx: f32,
    current_cy: f32,
    initialized: bool,
}

impl AutoReframeTracker {
    /// Creates and validates a new 9:16 `AutoReframeTracker`.
    pub fn new(config: AutoReframeConfig) -> OfflineAiResult<Self> {
        if config.frame_width < 9 || config.frame_height < 16 {
            return Err(OfflineAiError::InvalidArgument(
                "frame dimensions must be at least 9x16 for 9:16 auto-reframe".to_string(),
            ));
        }
        if !config.min_cutoff_hz.is_finite()
            || config.min_cutoff_hz <= 0.0
            || !config.beta.is_finite()
            || config.beta < 0.0
            || !config.d_cutoff_hz.is_finite()
            || config.d_cutoff_hz <= 0.0
            || !config.deadzone_px.is_finite()
            || config.deadzone_px < 0.0
            || !config.shot_snap_ratio.is_finite()
            || !(0.05..=1.0).contains(&config.shot_snap_ratio)
        {
            return Err(OfflineAiError::InvalidArgument(
                "invalid AutoReframeConfig filter or hysteresis parameters".to_string(),
            ));
        }

        let (crop_width, crop_height) = compute_9_16_crop_size(config.frame_width, config.frame_height);
        let init_cx = config.frame_width as f32 * 0.5;
        let init_cy = config.frame_height as f32 * 0.5;
        Ok(Self {
            config,
            crop_width,
            crop_height,
            filter_x: OneEuroFilter1D::new(config.min_cutoff_hz, config.beta, config.d_cutoff_hz),
            filter_y: OneEuroFilter1D::new(config.min_cutoff_hz, config.beta, config.d_cutoff_hz),
            current_cx: init_cx,
            current_cy: init_cy,
            initialized: false,
        })
    }

    /// Processes the next frame's optional subject detection and returns a strictly in-bounds 9:16 `CropRect`.
    pub fn update(
        &mut self,
        detection: Option<&SubjectBoundingBox>,
        dt_seconds: f32,
        is_shot_boundary: bool,
    ) -> OfflineAiResult<CropRect> {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return Err(OfflineAiError::InvalidArgument(
                "dt_seconds must be finite and > 0.0".to_string(),
            ));
        }

        if let Some(bbox) = detection
            && bbox.confidence.is_finite()
            && bbox.confidence >= self.config.min_confidence
            && bbox.width.is_finite()
            && bbox.height.is_finite()
            && bbox.x.is_finite()
            && bbox.y.is_finite()
        {
            let (raw_cx, raw_cy) = bbox.center();
            let clamped_cx = raw_cx.clamp(0.0, self.config.frame_width as f32);
            let clamped_cy = raw_cy.clamp(0.0, self.config.frame_height as f32);

            let jump_ratio = (clamped_cx - self.current_cx).abs() / self.config.frame_width as f32;
            let should_snap = !self.initialized
                || is_shot_boundary
                || jump_ratio >= self.config.shot_snap_ratio;

            if should_snap {
                self.filter_x.reset(clamped_cx);
                self.filter_y.reset(clamped_cy);
                self.current_cx = clamped_cx;
                self.current_cy = clamped_cy;
                self.initialized = true;
            } else {
                let target_x = if (clamped_cx - self.current_cx).abs() <= self.config.deadzone_px {
                    self.current_cx
                } else {
                    clamped_cx
                };
                let target_y = if (clamped_cy - self.current_cy).abs() <= self.config.deadzone_px {
                    self.current_cy
                } else {
                    clamped_cy
                };
                self.current_cx = self.filter_x.filter(target_x, dt_seconds);
                self.current_cy = self.filter_y.filter(target_y, dt_seconds);
            }
        }

        Ok(self.build_clamped_crop())
    }

    /// Returns the fixed 9:16 crop `(width, height)` computed for the configured source frame.
    #[must_use]
    pub const fn crop_dimensions(&self) -> (u32, u32) {
        (self.crop_width, self.crop_height)
    }

    fn build_clamped_crop(&self) -> CropRect {
        let max_x = self.config.frame_width.saturating_sub(self.crop_width);
        let max_y = self.config.frame_height.saturating_sub(self.crop_height);
        let x = (self.current_cx - self.crop_width as f32 * 0.5)
            .round()
            .clamp(0.0, max_x as f32) as u32;
        let y = (self.current_cy - self.crop_height as f32 * 0.5)
            .round()
            .clamp(0.0, max_y as f32) as u32;
        CropRect {
            x,
            y,
            width: self.crop_width,
            height: self.crop_height,
        }
    }
}

fn compute_9_16_crop_size(frame_width: u32, frame_height: u32) -> (u32, u32) {
    if u64::from(frame_width) * 16 >= u64::from(frame_height) * 9 {
        let w = (((u64::from(frame_height) * 9) + 8) / 16) as u32;
        (w.clamp(1, frame_width), frame_height)
    } else {
        let h = (((u64::from(frame_width) * 16) + 4) / 9) as u32;
        (frame_width, h.clamp(1, frame_height))
    }
}

/// Applies 3x3 edge-clamped box-feathering and soft alpha-threshold clamping
/// to a grayscale portrait segmentation alpha matte, preserving `[0, 255]` bounds.
pub fn feather_portrait_alpha_matte(
    alpha_matte: &[u8],
    width: usize,
    height: usize,
    low_threshold: u8,
    high_threshold: u8,
) -> OfflineAiResult<Vec<u8>> {
    if width == 0 || height == 0 {
        return Err(OfflineAiError::InvalidArgument(
            "alpha matte width and height must be > 0".to_string(),
        ));
    }
    let expected_len = width.checked_mul(height).ok_or_else(|| {
        OfflineAiError::InvalidArgument("alpha matte dimensions overflow usize".to_string())
    })?;
    if alpha_matte.len() != expected_len {
        return Err(OfflineAiError::InvalidArgument(format!(
            "alpha matte length mismatch: expected {expected_len}, got {}",
            alpha_matte.len()
        )));
    }
    if low_threshold >= high_threshold {
        return Err(OfflineAiError::InvalidArgument(format!(
            "low_threshold ({low_threshold}) must be < high_threshold ({high_threshold})"
        )));
    }

    let mut out = vec![0u8; expected_len];
    let range = f32::from(high_threshold - low_threshold);

    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y2 = (y + 1).min(height - 1);
        for x in 0..width {
            let x0 = x.saturating_sub(1);
            let x2 = (x + 1).min(width - 1);

            let sum = u32::from(alpha_matte[y0 * width + x0])
                + u32::from(alpha_matte[y0 * width + x])
                + u32::from(alpha_matte[y0 * width + x2])
                + u32::from(alpha_matte[y * width + x0])
                + u32::from(alpha_matte[y * width + x])
                + u32::from(alpha_matte[y * width + x2])
                + u32::from(alpha_matte[y2 * width + x0])
                + u32::from(alpha_matte[y2 * width + x])
                + u32::from(alpha_matte[y2 * width + x2]);
            let avg = (sum + 4) / 9;

            let clamped = if avg <= u32::from(low_threshold) {
                0u8
            } else if avg >= u32::from(high_threshold) {
                255u8
            } else {
                let norm = (avg as f32 - f32::from(low_threshold)) / range;
                (norm * 255.0).round().clamp(0.0, 255.0) as u8
            };
            out[y * width + x] = clamped;
        }
    }

    Ok(out)
}
