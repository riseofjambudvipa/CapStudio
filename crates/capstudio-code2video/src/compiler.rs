// SPDX-License-Identifier: Apache-2.0

//! Deterministic pure-Rust Code-to-Video compiler and per-frame draw-list evaluator.

use serde::{Deserialize, Serialize};

use crate::error::{Code2VideoError, Code2VideoResult};
use crate::scene_ir::{ALLOWED_WGSL_EFFECTS, ElementKind, SceneElement, SceneProgram, StickmanGesture};

/// Maximum supported output width (8K UHD).
pub const MAX_CANVAS_WIDTH: u32 = 7680;
/// Maximum supported output height (8K UHD).
pub const MAX_CANVAS_HEIGHT: u32 = 4320;
/// Maximum frames per scene program (1 hour at 120 fps).
pub const MAX_TOTAL_FRAMES: u64 = 432_000;

/// Evaluated draw instruction emitted for a single active element at a specific frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FrameDrawOp {
    KineticCaptionWord {
        element_id: String,
        active_word_index: usize,
        active_word: String,
        spring_scale: f32,
        trigger_sfx: bool,
    },
    ChartBars {
        element_id: String,
        title: String,
        bar_values: Vec<(String, f32)>,
    },
    StickmanPose {
        element_id: String,
        gesture: StickmanGesture,
        arm_angle_rad: f32,
        leg_angle_rad: f32,
        bob_offset_px: f32,
    },
    WgslEffectPass {
        element_id: String,
        shader_id: String,
        intensity: f32,
    },
}

/// Complete deterministic draw list for a single frame index.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompiledFrameDrawList {
    pub frame_index: u64,
    pub width: u32,
    pub height: u32,
    pub ops: Vec<FrameDrawOp>,
}

/// Validated, z-sorted, deterministically fingerprinted Code-to-Video compiled program.
#[derive(Debug, Clone)]
pub struct CompiledSceneProgram {
    width: u32,
    height: u32,
    fps: u32,
    total_frames: u64,
    sorted_elements: Vec<SceneElement>,
    fingerprint: u64,
}

impl CompiledSceneProgram {
    /// Validates and compiles a `SceneProgram` into a deterministic `CompiledSceneProgram`.
    pub fn compile(program: &SceneProgram) -> Code2VideoResult<Self> {
        if program.width == 0
            || program.height == 0
            || program.width > MAX_CANVAS_WIDTH
            || program.height > MAX_CANVAS_HEIGHT
        {
            return Err(Code2VideoError::InvalidCanvas {
                width: program.width,
                height: program.height,
            });
        }
        if program.fps == 0 || program.fps > 240 {
            return Err(Code2VideoError::InvalidTiming {
                reason: "fps must be in 1..=240",
            });
        }
        if program.total_frames == 0 || program.total_frames > MAX_TOTAL_FRAMES {
            return Err(Code2VideoError::InvalidTiming {
                reason: "total_frames must be in 1..=432000",
            });
        }
        if program.elements.is_empty() {
            return Err(Code2VideoError::EmptyScene);
        }

        for el in &program.elements {
            validate_element(el, program.total_frames)?;
        }

        let mut sorted_elements = program.elements.clone();
        sorted_elements.sort_by(|a, b| a.z_index.cmp(&b.z_index).then_with(|| a.id.cmp(&b.id)));
        let fingerprint = compute_program_fingerprint(
            program.width,
            program.height,
            program.fps,
            program.total_frames,
            &sorted_elements,
        );

        Ok(Self {
            width: program.width,
            height: program.height,
            fps: program.fps,
            total_frames: program.total_frames,
            sorted_elements,
            fingerprint,
        })
    }

    /// Returns a deterministic 64-bit FNV-1a fingerprint of the compiled scene IR.
    #[must_use]
    pub const fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    /// Returns the total compiled frame count.
    #[must_use]
    pub const fn total_frames(&self) -> u64 {
        self.total_frames
    }

    /// Returns the target frames per second.
    #[must_use]
    pub const fn fps(&self) -> u32 {
        self.fps
    }

    /// Evaluates the exact deterministic draw list for `frame_index`.
    pub fn evaluate_frame(&self, frame_index: u64) -> Code2VideoResult<CompiledFrameDrawList> {
        if frame_index >= self.total_frames {
            return Err(Code2VideoError::FrameOutOfRange {
                frame_index,
                total_frames: self.total_frames,
            });
        }

        let mut ops = Vec::new();
        for el in &self.sorted_elements {
            if frame_index < el.start_frame || frame_index >= el.end_frame {
                continue;
            }
            let span = (el.end_frame - el.start_frame) as f32;
            let local_frame = frame_index - el.start_frame;
            let norm_t = (local_frame as f32) / span.max(1.0);

            match &el.kind {
                ElementKind::KineticTypography {
                    words,
                    sfx_trigger_per_word,
                    curve,
                    ..
                } => {
                    let word_count = words.len();
                    let active_idx = ((norm_t * word_count as f32).floor() as usize)
                        .min(word_count.saturating_sub(1));
                    let prev_idx = if local_frame == 0 {
                        None
                    } else {
                        let prev_t = ((local_frame - 1) as f32) / span.max(1.0);
                        Some(
                            ((prev_t * word_count as f32).floor() as usize)
                                .min(word_count.saturating_sub(1)),
                        )
                    };
                    let word_progress = (norm_t * word_count as f32) - active_idx as f32;
                    let spring_scale = 0.85 + 0.25 * curve.evaluate(word_progress)?;
                    let trigger_sfx =
                        *sfx_trigger_per_word && (local_frame == 0 || prev_idx != Some(active_idx));

                    ops.push(FrameDrawOp::KineticCaptionWord {
                        element_id: el.id.clone(),
                        active_word_index: active_idx,
                        active_word: words[active_idx].clone(),
                        spring_scale,
                        trigger_sfx,
                    });
                }
                ElementKind::AnimatedBarChart {
                    title,
                    series,
                    curve,
                } => {
                    let progress = curve.evaluate(norm_t)?;
                    let bar_values = series
                        .iter()
                        .map(|d| (d.label.clone(), d.target_value * progress))
                        .collect();
                    ops.push(FrameDrawOp::ChartBars {
                        element_id: el.id.clone(),
                        title: title.clone(),
                        bar_values,
                    });
                }
                ElementKind::StickmanActor { gesture, cycles } => {
                    let phase = norm_t * (*cycles) * std::f32::consts::TAU;
                    let swing = phase.sin() * 0.55;
                    let bob = (phase * 2.0).sin().abs() * 6.0;
                    ops.push(FrameDrawOp::StickmanPose {
                        element_id: el.id.clone(),
                        gesture: *gesture,
                        arm_angle_rad: swing,
                        leg_angle_rad: -swing,
                        bob_offset_px: bob,
                    });
                }
                ElementKind::WgslPostEffect {
                    shader_id,
                    intensity,
                } => {
                    ops.push(FrameDrawOp::WgslEffectPass {
                        element_id: el.id.clone(),
                        shader_id: shader_id.clone(),
                        intensity: *intensity,
                    });
                }
            }
        }

        Ok(CompiledFrameDrawList {
            frame_index,
            width: self.width,
            height: self.height,
            ops,
        })
    }
}

fn validate_element(el: &SceneElement, total_frames: u64) -> Code2VideoResult<()> {
    if el.id.trim().is_empty() {
        return Err(Code2VideoError::InvalidElement {
            element_id: "<empty>".to_owned(),
            reason: "element id must not be empty",
        });
    }
    if el.start_frame >= el.end_frame || el.end_frame > total_frames {
        return Err(Code2VideoError::InvalidElement {
            element_id: el.id.clone(),
            reason: "element frame range must satisfy start_frame < end_frame <= total_frames",
        });
    }

    match &el.kind {
        ElementKind::KineticTypography { words, curve, .. } => {
            curve.validate()?;
            if words.is_empty() || words.iter().any(|w| w.trim().is_empty()) {
                return Err(Code2VideoError::InvalidElement {
                    element_id: el.id.clone(),
                    reason: "kinetic typography requires non-empty words",
                });
            }
        }
        ElementKind::AnimatedBarChart { series, curve, .. } => {
            curve.validate()?;
            if series.is_empty()
                || series
                    .iter()
                    .any(|d| !d.target_value.is_finite() || d.target_value < 0.0)
            {
                return Err(Code2VideoError::InvalidElement {
                    element_id: el.id.clone(),
                    reason: "animated chart requires non-empty finite non-negative series",
                });
            }
        }
        ElementKind::StickmanActor { cycles, .. } => {
            if !cycles.is_finite() || *cycles <= 0.0 {
                return Err(Code2VideoError::InvalidElement {
                    element_id: el.id.clone(),
                    reason: "stickman cycles must be finite and positive",
                });
            }
        }
        ElementKind::WgslPostEffect {
            shader_id,
            intensity,
        } => {
            if !ALLOWED_WGSL_EFFECTS.contains(&shader_id.as_str()) {
                return Err(Code2VideoError::UnknownShaderEffect {
                    shader_id: shader_id.clone(),
                });
            }
            if !intensity.is_finite() || !(0.0..=1.0).contains(intensity) {
                return Err(Code2VideoError::InvalidElement {
                    element_id: el.id.clone(),
                    reason: "WGSL effect intensity must be in [0.0, 1.0]",
                });
            }
        }
    }

    Ok(())
}

fn compute_program_fingerprint(
    width: u32,
    height: u32,
    fps: u32,
    total_frames: u64,
    elements: &[SceneElement],
) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    };
    mix(&width.to_le_bytes());
    mix(&height.to_le_bytes());
    mix(&fps.to_le_bytes());
    mix(&total_frames.to_le_bytes());
    for el in elements {
        mix(el.id.as_bytes());
        mix(&el.z_index.to_le_bytes());
        mix(&el.start_frame.to_le_bytes());
        mix(&el.end_frame.to_le_bytes());
        match &el.kind {
            ElementKind::KineticTypography {
                words,
                highlight_color_hex,
                sfx_trigger_per_word,
                curve,
            } => {
                mix(&[0]);
                mix(&(words.len() as u64).to_le_bytes());
                for word in words {
                    mix(&(word.len() as u64).to_le_bytes());
                    mix(word.as_bytes());
                }
                mix(highlight_color_hex.as_bytes());
                mix(&[u8::from(*sfx_trigger_per_word)]);
                curve.mix_into_hash(&mut mix);
            }
            ElementKind::AnimatedBarChart {
                title,
                series,
                curve,
            } => {
                mix(&[1]);
                mix(&(title.len() as u64).to_le_bytes());
                mix(title.as_bytes());
                mix(&(series.len() as u64).to_le_bytes());
                for datum in series {
                    mix(&(datum.label.len() as u64).to_le_bytes());
                    mix(datum.label.as_bytes());
                    mix(&datum.target_value.to_bits().to_le_bytes());
                }
                curve.mix_into_hash(&mut mix);
            }
            ElementKind::StickmanActor { gesture, cycles } => {
                mix(&[2]);
                let g_tag = match gesture {
                    StickmanGesture::ExplainPointRight => 0_u8,
                    StickmanGesture::WalkCycle => 1_u8,
                    StickmanGesture::Celebrate => 2_u8,
                };
                mix(&[g_tag]);
                mix(&cycles.to_bits().to_le_bytes());
            }
            ElementKind::WgslPostEffect {
                shader_id,
                intensity,
            } => {
                mix(&[3]);
                mix(&(shader_id.len() as u64).to_le_bytes());
                mix(shader_id.as_bytes());
                mix(&intensity.to_bits().to_le_bytes());
            }
        }
    }
    hash
}
