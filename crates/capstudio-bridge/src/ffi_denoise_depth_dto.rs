// SPDX-License-Identifier: Apache-2.0

//! Serde DTO types for `ffi_denoise_depth.rs`.

use capstudio_ai_offline::{DeviceTier, EnhanceMattingTask};
use capstudio_shaders::DepthCompositeUniforms;
use serde::{Deserialize, Serialize};

const fn default_device_tier() -> DeviceTier {
    DeviceTier::Mobile128Mb
}

const fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TaskKindDto {
    SpeechDenoise,
    PortraitMatting,
}

impl From<TaskKindDto> for EnhanceMattingTask {
    fn from(value: TaskKindDto) -> Self {
        match value {
            TaskKindDto::SpeechDenoise => Self::SpeechDenoise,
            TaskKindDto::PortraitMatting => Self::PortraitMatting,
        }
    }
}

impl From<EnhanceMattingTask> for TaskKindDto {
    fn from(value: EnhanceMattingTask) -> Self {
        match value {
            EnhanceMattingTask::SpeechDenoise => Self::SpeechDenoise,
            EnhanceMattingTask::PortraitMatting => Self::PortraitMatting,
        }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct CustomDenoiseMattingModelInput {
    pub(super) model_id: String,
    pub(super) task: TaskKindDto,
    pub(super) license_spdx: String,
    pub(super) weight_mib: f32,
    pub(super) estimated_ram_mb: u32,
    pub(super) sha256_hex: String,
    #[serde(default)]
    pub(super) sample_rate_hz: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub(super) struct MattingModeHint {
    pub(super) is_export: bool,
    pub(super) is_object_cutout: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct EmaMatteProbeInput {
    pub(super) prev_matte: Vec<u8>,
    pub(super) curr_matte: Vec<u8>,
    pub(super) alpha: f32,
    #[serde(default)]
    pub(super) include_smoothed_matte: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct DenoiseMattingProbeRequest {
    #[serde(default = "default_device_tier")]
    pub(super) device_tier: DeviceTier,
    #[serde(default = "default_true")]
    pub(super) include_default_models: bool,
    #[serde(default)]
    pub(super) custom_models: Vec<CustomDenoiseMattingModelInput>,
    #[serde(default)]
    pub(super) activate_model_id: Option<String>,
    #[serde(default)]
    pub(super) activate_payload_utf8: Option<String>,
    #[serde(default)]
    pub(super) activate_payload_bytes: Option<Vec<u8>>,
    #[serde(default)]
    pub(super) sample_rate_hz_hint: Option<u32>,
    #[serde(default)]
    pub(super) matting_mode_hint: Option<MattingModeHint>,
    #[serde(default)]
    pub(super) ema_probe: Option<EmaMatteProbeInput>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub(super) struct DepthUniformsDto {
    pub(super) matte_threshold: f32,
    pub(super) edge_feather: f32,
    pub(super) spill_suppress: f32,
    pub(super) caption_opacity: f32,
}

impl From<DepthUniformsDto> for DepthCompositeUniforms {
    fn from(dto: DepthUniformsDto) -> Self {
        Self {
            matte_threshold: dto.matte_threshold,
            edge_feather: dto.edge_feather,
            spill_suppress: dto.spill_suppress,
            caption_opacity: dto.caption_opacity,
        }
    }
}

impl From<DepthCompositeUniforms> for DepthUniformsDto {
    fn from(u: DepthCompositeUniforms) -> Self {
        Self {
            matte_threshold: u.matte_threshold,
            edge_feather: u.edge_feather,
            spill_suppress: u.spill_suppress,
            caption_opacity: u.caption_opacity,
        }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct DepthBehindSubjectProbeRequest {
    pub(super) width: u32,
    pub(super) height: u32,
    #[serde(default)]
    pub(super) uniforms: Option<DepthUniformsDto>,
    pub(super) bg_rgba: Vec<u8>,
    pub(super) caption_rgba: Vec<u8>,
    pub(super) fg_rgba: Vec<u8>,
    pub(super) matte_r8: Vec<u8>,
    #[serde(default)]
    pub(super) include_output_rgba: bool,
}
