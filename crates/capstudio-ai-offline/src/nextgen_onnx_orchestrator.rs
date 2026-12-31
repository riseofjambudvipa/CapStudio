// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Unified Next-Gen 2027 & Post-2027 ONNX Sequential LRU Mobile Pipeline Orchestrator.
//!
//! Unifies all 7 commercial-safe local INT8 ONNX models (`SigLIP 2`, `SAM 2.1 Hiera-Tiny`,
//! `Video Depth Anything Small`, `HTDemucs`, `Voxtral Mini 4B Realtime`, `gsplat`, and
//! `MuseTalk 1.5`) behind a single fail-closed positive model-family firewall and
//! deterministic sequential LRU residency scheduler guaranteeing `peak_ram_mib <= 128 MiB`
//! and exact `0-LSB` bypass.

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::nextgen_post2027_onnx::Post2027ModelKind;
use crate::nextgen_vision_onnx::NextGenVisionModelKind;

/// Hard mobile RAM ceiling in MiB (`128 MiB`) enforced across sequential ONNX stages.
pub const NEXTGEN_ONNX_RAM_CEILING_MIB: u32 = 128;

/// Maximum number of stages permitted in a single sequential pipeline plan.
pub const MAX_NEXTGEN_ONNX_STAGES: usize = 16;

const ALLOWED_SPDX: &[&str] = &["apache20", "mit", "bsd2clause", "bsd3clause", "cc010"];

const BANNED_TOKENS: &[&str] = &[
    "mobileclip",
    "edgesam",
    "slab10",
    "samhq",
    "mmaudio",
    "audiocraft",
    "musicgen",
    "audiogen",
    "wav2lip",
    "sadtalker",
    "liveportrait",
    "latentsync",
    "inria3dgs",
    "graphdeco",
    "depthanythingv2base",
    "depthanythingv2large",
    "depthanythingv2giant",
    "videodepthanythingbase",
    "videodepthanythinglarge",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];

/// Unified commercial-safe 2027 & Post-2027 local ONNX model stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NextGenOnnxStageKind {
    /// Apache-2.0 SigLIP 2 Base Patch16 INT8 multimodal encoder (`118 MiB`).
    Siglip2BaseInt8,
    /// Apache-2.0 SAM 2.1 Hiera-Tiny INT8 promptable mask decoder (`96 MiB`).
    Sam21HieraTinyInt8,
    /// Apache-2.0 Video Depth Anything Small INT8 temporal depth estimator (`88 MiB`).
    VideoDepthAnythingSmallInt8,
    /// MIT HTDemucs 4/6-stem neural audio separator (`112 MiB`).
    HtdemucsInt8,
    /// Apache-2.0 Voxtral Mini 4B Realtime `< 200 ms` streaming ASR (`118 MiB`).
    VoxtralMini4bRealtimeInt8,
    /// Apache-2.0 gsplat 3D/4D Gaussian Splatting relighting kernel (`96 MiB`).
    GsplatWebGpuV1,
    /// Apache-2.0 MuseTalk 1.5 zero-shot local lip-sync (`116 MiB`).
    MuseTalk15Int8,
}

impl NextGenOnnxStageKind {
    /// All 7 supported commercial-safe 2027 & Post-2027 stages.
    pub const ALL: [Self; 7] = [
        Self::Siglip2BaseInt8,
        Self::Sam21HieraTinyInt8,
        Self::VideoDepthAnythingSmallInt8,
        Self::HtdemucsInt8,
        Self::VoxtralMini4bRealtimeInt8,
        Self::GsplatWebGpuV1,
        Self::MuseTalk15Int8,
    ];

    /// Canonical commercial-safe model identifier.
    #[must_use]
    pub const fn model_id(self) -> &'static str {
        match self {
            Self::Siglip2BaseInt8 => NextGenVisionModelKind::Siglip2BaseInt8.model_id(),
            Self::Sam21HieraTinyInt8 => NextGenVisionModelKind::Sam21HieraTinyInt8.model_id(),
            Self::VideoDepthAnythingSmallInt8 => {
                NextGenVisionModelKind::VideoDepthAnythingSmallInt8.model_id()
            }
            Self::HtdemucsInt8 => Post2027ModelKind::HtdemucsInt8.model_id(),
            Self::VoxtralMini4bRealtimeInt8 => {
                Post2027ModelKind::VoxtralMini4bRealtimeInt8.model_id()
            }
            Self::GsplatWebGpuV1 => Post2027ModelKind::GsplatWebGpuV1.model_id(),
            Self::MuseTalk15Int8 => Post2027ModelKind::MuseTalk15Int8.model_id(),
        }
    }

    /// Verified permissive SPDX license identifier.
    #[must_use]
    pub const fn license_spdx(self) -> &'static str {
        match self {
            Self::HtdemucsInt8 => "MIT",
            _ => "Apache-2.0",
        }
    }

    /// Estimated peak session RAM footprint in MiB (`<= 128 MiB`).
    #[must_use]
    pub const fn estimated_ram_mib(self) -> u32 {
        match self {
            Self::Siglip2BaseInt8 => NextGenVisionModelKind::Siglip2BaseInt8.estimated_ram_mb(),
            Self::Sam21HieraTinyInt8 => NextGenVisionModelKind::Sam21HieraTinyInt8.estimated_ram_mb(),
            Self::VideoDepthAnythingSmallInt8 => {
                NextGenVisionModelKind::VideoDepthAnythingSmallInt8.estimated_ram_mb()
            }
            Self::HtdemucsInt8 => Post2027ModelKind::HtdemucsInt8.estimated_ram_mb(),
            Self::VoxtralMini4bRealtimeInt8 => {
                Post2027ModelKind::VoxtralMini4bRealtimeInt8.estimated_ram_mb()
            }
            Self::GsplatWebGpuV1 => Post2027ModelKind::GsplatWebGpuV1.estimated_ram_mb(),
            Self::MuseTalk15Int8 => Post2027ModelKind::MuseTalk15Int8.estimated_ram_mb(),
        }
    }

    /// Deterministic offline latency estimate in milliseconds for mobile INT8 execution.
    #[must_use]
    pub const fn estimated_latency_ms(self) -> u32 {
        match self {
            Self::Siglip2BaseInt8 => 28,
            Self::Sam21HieraTinyInt8 => 42,
            Self::VideoDepthAnythingSmallInt8 => 35,
            Self::HtdemucsInt8 => 85,
            Self::VoxtralMini4bRealtimeInt8 => 140,
            Self::GsplatWebGpuV1 => 9,
            Self::MuseTalk15Int8 => 33,
        }
    }
}

/// Requested model stage entry in a sequential ONNX pipeline plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextGenOnnxStageSpec {
    /// Model identifier (e.g. `"siglip2-base-patch16-int8"`).
    pub model_id: String,
    /// Declared SPDX license (e.g. `"Apache-2.0"` or `"MIT"`).
    pub license: String,
    /// Optional explicit RAM estimate override in MiB (`1..=128`).
    #[serde(default)]
    pub ram_mib_override: Option<u32>,
}

/// Input request for [`plan_nextgen_onnx_pipeline`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextGenOnnxPlanRequest {
    /// Ordered sequence of commercial-safe ONNX stages (`1..=16`).
    pub stages: Vec<NextGenOnnxStageSpec>,
    /// Peak resident RAM ceiling in MiB (`1..=128`, default `128`).
    pub ram_ceiling_mib: u32,
    /// When `true`, guarantees exact `0-LSB` bypass with zero model loads.
    pub bypass: bool,
}

impl Default for NextGenOnnxPlanRequest {
    fn default() -> Self {
        Self {
            stages: vec![
                NextGenOnnxStageSpec {
                    model_id: NextGenOnnxStageKind::Siglip2BaseInt8.model_id().to_owned(),
                    license: "Apache-2.0".to_owned(),
                    ram_mib_override: None,
                },
                NextGenOnnxStageSpec {
                    model_id: NextGenOnnxStageKind::Sam21HieraTinyInt8.model_id().to_owned(),
                    license: "Apache-2.0".to_owned(),
                    ram_mib_override: None,
                },
                NextGenOnnxStageSpec {
                    model_id: NextGenOnnxStageKind::VideoDepthAnythingSmallInt8
                        .model_id()
                        .to_owned(),
                    license: "Apache-2.0".to_owned(),
                    ram_mib_override: None,
                },
            ],
            ram_ceiling_mib: NEXTGEN_ONNX_RAM_CEILING_MIB,
            bypass: false,
        }
    }
}

/// Scheduled execution step produced by the sequential LRU orchestrator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledOnnxStep {
    /// Zero-based stage order in the pipeline.
    pub step_index: usize,
    /// Resolved canonical stage kind.
    pub kind: NextGenOnnxStageKind,
    /// Canonical model identifier.
    pub model_id: String,
    /// Verified SPDX license.
    pub license: String,
    /// Stage RAM footprint in MiB.
    pub ram_mib: u32,
    /// True if the model was already resident in the LRU cache.
    pub cache_hit: bool,
    /// Models evicted before loading this stage to preserve `ram_ceiling_mib`.
    pub evicted_models: Vec<String>,
    /// Total resident RAM immediately after this stage loads.
    pub resident_after_mib: u32,
    /// Estimated stage execution latency in milliseconds.
    pub estimated_latency_ms: u32,
}

/// Complete deterministic execution plan from [`plan_nextgen_onnx_pipeline`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextGenOnnxPlanReport {
    /// Enforced RAM ceiling in MiB (`<= 128`).
    pub ram_ceiling_mib: u32,
    /// Peak resident RAM observed across all scheduled steps.
    pub peak_ram_mib: u32,
    /// True if `peak_ram_mib <= ram_ceiling_mib`.
    pub within_mobile_ram_cap: bool,
    /// Total LRU evictions performed across the pipeline.
    pub total_evictions: usize,
    /// Total cache hits across repeated stages.
    pub total_cache_hits: usize,
    /// Total estimated pipeline latency in milliseconds.
    pub total_estimated_latency_ms: u64,
    /// True when exact `0-LSB` bypass skipped all model loads.
    pub zero_lsb_bypass: bool,
    /// Scheduled execution steps.
    pub steps: Vec<ScheduledOnnxStep>,
}

fn norm_ascii(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Fail-closed positive model-family allowlist and commercial-safe SPDX license firewall.
pub fn validate_nextgen_onnx_stage(
    model_id: &str,
    license: &str,
) -> OfflineAiResult<NextGenOnnxStageKind> {
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err(OfflineAiError::InvalidArgument(
            "model_id and license must be strictly ASCII".to_owned(),
        ));
    }
    let norm_id = norm_ascii(model_id);
    let norm_lic = norm_ascii(license);
    if norm_id.is_empty() || norm_lic.is_empty() {
        return Err(OfflineAiError::InvalidArgument(
            "model_id and license must not be empty".to_owned(),
        ));
    }
    for banned in BANNED_TOKENS {
        if norm_id.contains(banned) || norm_lic.contains(banned) {
            return Err(OfflineAiError::DisallowedLicense {
                model_id: model_id.to_owned(),
                license: license.to_owned(),
            });
        }
    }
    if !ALLOWED_SPDX.contains(&norm_lic.as_str()) {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_owned(),
            license: license.to_owned(),
        });
    }

    let kind = if norm_id.contains("siglip2") {
        NextGenOnnxStageKind::Siglip2BaseInt8
    } else if norm_id.contains("sam21") && norm_id.contains("hieratiny") {
        NextGenOnnxStageKind::Sam21HieraTinyInt8
    } else if (norm_id.contains("videodepthanything") || norm_id.contains("depthanythingv2"))
        && norm_id.contains("small")
    {
        NextGenOnnxStageKind::VideoDepthAnythingSmallInt8
    } else if norm_id.contains("htdemucs") || norm_id.contains("demucsv4") {
        NextGenOnnxStageKind::HtdemucsInt8
    } else if norm_id.contains("voxtral") && norm_id.contains("realtime") {
        NextGenOnnxStageKind::VoxtralMini4bRealtimeInt8
    } else if norm_id.contains("gsplat") {
        NextGenOnnxStageKind::GsplatWebGpuV1
    } else if norm_id.contains("musetalk") {
        NextGenOnnxStageKind::MuseTalk15Int8
    } else {
        return Err(OfflineAiError::DisallowedLicense {
            model_id: model_id.to_owned(),
            license: format!("{license} (unapproved model family)"),
        });
    };
    Ok(kind)
}

/// Plans a deterministic sequential LRU ONNX pipeline strictly within `ram_ceiling_mib <= 128`.
pub fn plan_nextgen_onnx_pipeline(
    req: &NextGenOnnxPlanRequest,
) -> OfflineAiResult<NextGenOnnxPlanReport> {
    if req.ram_ceiling_mib == 0 || req.ram_ceiling_mib > NEXTGEN_ONNX_RAM_CEILING_MIB {
        return Err(OfflineAiError::InvalidArgument(format!(
            "ram_ceiling_mib ({}) must be within 1..={NEXTGEN_ONNX_RAM_CEILING_MIB}",
            req.ram_ceiling_mib
        )));
    }
    if req.stages.is_empty() || req.stages.len() > MAX_NEXTGEN_ONNX_STAGES {
        return Err(OfflineAiError::InvalidArgument(format!(
            "stages length ({}) must be within 1..={MAX_NEXTGEN_ONNX_STAGES}",
            req.stages.len()
        )));
    }

    // Validate all stages fail-closed even when bypass is requested.
    let mut validated: Vec<(NextGenOnnxStageKind, u32)> = Vec::with_capacity(req.stages.len());
    for stage in &req.stages {
        let kind = validate_nextgen_onnx_stage(&stage.model_id, &stage.license)?;
        let ram_mib = stage.ram_mib_override.unwrap_or_else(|| kind.estimated_ram_mib());
        if ram_mib == 0 || ram_mib > req.ram_ceiling_mib {
            return Err(OfflineAiError::MemoryBudgetExceeded {
                model_id: kind.model_id().to_owned(),
                required_mb: ram_mib,
                limit_mb: req.ram_ceiling_mib,
            });
        }
        validated.push((kind, ram_mib));
    }

    if req.bypass {
        return Ok(NextGenOnnxPlanReport {
            ram_ceiling_mib: req.ram_ceiling_mib,
            peak_ram_mib: 0,
            within_mobile_ram_cap: true,
            total_evictions: 0,
            total_cache_hits: 0,
            total_estimated_latency_ms: 0,
            zero_lsb_bypass: true,
            steps: Vec::new(),
        });
    }

    // LRU queue: front = least-recently-used, back = most-recently-used.
    let mut lru: Vec<(NextGenOnnxStageKind, u32)> = Vec::new();
    let mut resident_ram: u32 = 0;
    let mut peak_ram_mib: u32 = 0;
    let mut total_evictions: usize = 0;
    let mut total_cache_hits: usize = 0;
    let mut total_estimated_latency_ms: u64 = 0;
    let mut steps: Vec<ScheduledOnnxStep> = Vec::with_capacity(validated.len());

    for (step_index, (kind, ram_mib)) in validated.into_iter().enumerate() {
        let mut evicted_models: Vec<String> = Vec::new();
        let cache_hit = if let Some(pos) = lru.iter().position(|(k, _)| *k == kind) {
            let entry = lru.remove(pos);
            lru.push(entry);
            total_cache_hits += 1;
            true
        } else {
            while resident_ram.saturating_add(ram_mib) > req.ram_ceiling_mib {
                let Some((ev_kind, ev_ram)) = lru.first().copied() else {
                    return Err(OfflineAiError::MemoryBudgetExceeded {
                        model_id: kind.model_id().to_owned(),
                        required_mb: ram_mib,
                        limit_mb: req.ram_ceiling_mib,
                    });
                };
                lru.remove(0);
                resident_ram = resident_ram.saturating_sub(ev_ram);
                evicted_models.push(ev_kind.model_id().to_owned());
                total_evictions += 1;
            }
            lru.push((kind, ram_mib));
            resident_ram = resident_ram.saturating_add(ram_mib);
            false
        };

        peak_ram_mib = peak_ram_mib.max(resident_ram);
        let lat = kind.estimated_latency_ms();
        total_estimated_latency_ms = total_estimated_latency_ms.saturating_add(u64::from(lat));
        steps.push(ScheduledOnnxStep {
            step_index,
            kind,
            model_id: kind.model_id().to_owned(),
            license: kind.license_spdx().to_owned(),
            ram_mib,
            cache_hit,
            evicted_models,
            resident_after_mib: resident_ram,
            estimated_latency_ms: lat,
        });
    }

    Ok(NextGenOnnxPlanReport {
        ram_ceiling_mib: req.ram_ceiling_mib,
        peak_ram_mib,
        within_mobile_ram_cap: peak_ram_mib <= req.ram_ceiling_mib,
        total_evictions,
        total_cache_hits,
        total_estimated_latency_ms,
        zero_lsb_bypass: false,
        steps,
    })
}
