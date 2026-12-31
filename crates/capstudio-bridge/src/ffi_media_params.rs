// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Parameter schemas, defaults, and safe path validation for the C-ABI FFI MP4
//! export and probe surface.

use std::path::{Component, Path, PathBuf};

use capstudio_render::budget::RenderSurfaceTier;
use serde::{Deserialize, Serialize};

const MAX_EXPORT_WIDTH: u16 = 3_840;
const MAX_EXPORT_HEIGHT: u16 = 2_160;
const MAX_EXPORT_FPS: u32 = 120;
const MAX_EXPORT_FRAMES: u32 = 600;
const MIN_AUDIO_RATE: u32 = 8_000;
const MAX_AUDIO_RATE: u32 = 192_000;
const MAX_AUDIO_CHANNELS: u16 = 8;

/// JSON request payload accepted by `capstudio_export_sample_mp4_json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SampleMp4ExportParams {
    /// Output frame width in pixels (must be non-zero, even, and `<= 3840`).
    #[serde(default = "default_width")]
    pub width: u16,
    /// Output frame height in pixels (must be non-zero, even, and `<= 2160`).
    #[serde(default = "default_height")]
    pub height: u16,
    /// Target frames per second (`1..=120`).
    #[serde(default = "default_fps")]
    pub fps: u32,
    /// Number of animated frames to composite and mux (`1..=600`).
    #[serde(default = "default_frame_count")]
    pub frame_count: u32,
    /// Whether to mux a synchronized Opus audio track alongside AV1 video.
    #[serde(default = "default_include_audio")]
    pub include_audio: bool,
    /// Audio sample rate in Hz (`8_000..=192_000`).
    #[serde(default = "default_audio_sample_rate")]
    pub audio_sample_rate: u32,
    /// Audio channel count (`1..=8`).
    #[serde(default = "default_audio_channels")]
    pub audio_channels: u16,
    /// Whether to enforce bit-exact Preview == Export parity during compositing.
    #[serde(default = "default_verify_parity")]
    pub verify_parity: bool,
    /// Hardware VRAM budget tier for the headless compositor.
    #[serde(default = "default_surface_tier")]
    pub surface_tier: RenderSurfaceTier,
}

const fn default_width() -> u16 {
    320
}

const fn default_height() -> u16 {
    180
}

const fn default_fps() -> u32 {
    30
}

const fn default_frame_count() -> u32 {
    6
}

const fn default_include_audio() -> bool {
    true
}

const fn default_audio_sample_rate() -> u32 {
    48_000
}

const fn default_audio_channels() -> u16 {
    2
}

const fn default_verify_parity() -> bool {
    true
}

const fn default_surface_tier() -> RenderSurfaceTier {
    RenderSurfaceTier::DesktopStandard
}

impl Default for SampleMp4ExportParams {
    fn default() -> Self {
        Self {
            width: default_width(),
            height: default_height(),
            fps: default_fps(),
            frame_count: default_frame_count(),
            include_audio: default_include_audio(),
            audio_sample_rate: default_audio_sample_rate(),
            audio_channels: default_audio_channels(),
            verify_parity: default_verify_parity(),
            surface_tier: default_surface_tier(),
        }
    }
}

impl SampleMp4ExportParams {
    /// Validates render and container parameters before executing the pipeline.
    pub fn validate(&self) -> Result<(), String> {
        if self.width == 0
            || self.height == 0
            || !self.width.is_multiple_of(2)
            || !self.height.is_multiple_of(2)
            || self.width > MAX_EXPORT_WIDTH
            || self.height > MAX_EXPORT_HEIGHT
        {
            return Err(format!(
                "invalid dimensions {}x{}: must be non-zero even integers within {}x{}",
                self.width, self.height, MAX_EXPORT_WIDTH, MAX_EXPORT_HEIGHT
            ));
        }
        if self.fps == 0 || self.fps > MAX_EXPORT_FPS {
            return Err(format!(
                "invalid fps {}: must be within 1..={MAX_EXPORT_FPS}",
                self.fps
            ));
        }
        if self.frame_count == 0 || self.frame_count > MAX_EXPORT_FRAMES {
            return Err(format!(
                "invalid frame_count {}: must be within 1..={MAX_EXPORT_FRAMES}",
                self.frame_count
            ));
        }
        if self.audio_sample_rate < MIN_AUDIO_RATE || self.audio_sample_rate > MAX_AUDIO_RATE {
            return Err(format!(
                "invalid audio_sample_rate {}: must be within {MIN_AUDIO_RATE}..={MAX_AUDIO_RATE}",
                self.audio_sample_rate
            ));
        }
        if self.audio_channels == 0 || self.audio_channels > MAX_AUDIO_CHANNELS {
            return Err(format!(
                "invalid audio_channels {}: must be within 1..={MAX_AUDIO_CHANNELS}",
                self.audio_channels
            ));
        }
        const MAX_TOTAL_RGBA_BYTES: u64 = 128 * 1024 * 1024;
        let total_rgba_bytes = u64::from(self.width)
            .checked_mul(u64::from(self.height))
            .and_then(|px| px.checked_mul(4))
            .and_then(|frame_bytes| frame_bytes.checked_mul(u64::from(self.frame_count)))
            .ok_or_else(|| "export RGBA byte calculation overflow".to_owned())?;
        if total_rgba_bytes > MAX_TOTAL_RGBA_BYTES {
            return Err(format!(
                "export RGBA sequence ({total_rgba_bytes} bytes) exceeds 128 MiB safety budget"
            ));
        }
        Ok(())
    }
}

/// Validates that `raw_path` is a safe `.mp4` file path with no traversal segments.
pub fn validate_safe_mp4_path(raw_path: &str, require_existing: bool) -> Result<PathBuf, String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err("path must not be empty".to_string());
    }
    if trimmed.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7F) {
        return Err("path contains disallowed control characters".to_string());
    }
    // Block both POSIX (`../`) and Windows (`..\`) traversal segments cross-platform.
    for segment in trimmed.split(['/', '\\']) {
        if segment == ".." {
            return Err("path traversal segment '..' is not allowed".to_string());
        }
    }

    let path = Path::new(trimmed);
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err("path traversal component '..' is not allowed".to_string());
        }
    }

    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return Err("path must have a .mp4 file extension".to_string());
    };
    if !ext.eq_ignore_ascii_case("mp4") {
        return Err(format!(
            "unsupported file extension '.{ext}': expected .mp4"
        ));
    }
    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
        return Err("path must include a valid file name".to_string());
    };
    if stem.trim().is_empty() || stem.starts_with('.') {
        return Err("path must include a non-hidden file stem".to_string());
    }

    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("path must not be a symbolic link".to_string());
    }
    if require_existing {
        if !path.exists() {
            return Err("mp4 file does not exist".to_string());
        }
        if !path.is_file() {
            return Err("mp4 path must reference a regular file".to_string());
        }
    } else if path.exists() && path.is_dir() {
        return Err("output path must not be a directory".to_string());
    }

    Ok(path.to_path_buf())
}
