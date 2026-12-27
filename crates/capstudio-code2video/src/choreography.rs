// SPDX-License-Identifier: Apache-2.0

//! Stateless pure-time `render_at(t)` choreography engine with 9:16 safe-zone clamping
//! and stills-first contact-sheet sampling (`--snap` QA pattern).

use serde::{Deserialize, Serialize};

use crate::easing::MotionCurve;
use crate::error::{Code2VideoError, Code2VideoResult};

/// Normalized horizontal minimum bound for 9:16 vertical safe zone (120 / 1080).
pub const VROLL_SAFE_X_MIN: f32 = 120.0 / 1080.0;
/// Normalized horizontal maximum bound for 9:16 vertical safe zone (780 / 1080).
pub const VROLL_SAFE_X_MAX: f32 = 780.0 / 1080.0;
/// Normalized vertical minimum bound for 9:16 vertical safe zone (288 / 1920).
pub const VROLL_SAFE_Y_MIN: f32 = 288.0 / 1920.0;
/// Normalized vertical maximum bound for 9:16 vertical safe zone (1248 / 1920).
pub const VROLL_SAFE_Y_MAX: f32 = 1248.0 / 1920.0;

const PHASE_FRACTION: f32 = 0.25;
const SLIDE_OFFSET_NORM: f32 = 0.08;
const SAFE_ZONE_EPS: f32 = 1e-5;

/// Evaluated 2D transform state for a choreography node at an exact timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform2D {
    pub x: f32,
    pub y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation_rad: f32,
    pub opacity: f32,
    pub anchor_x: f32,
    pub anchor_y: f32,
}

impl Transform2D {
    /// Returns a hidden transform anchored at `(base_x, base_y)`.
    #[must_use]
    pub const fn hidden_at(base_x: f32, base_y: f32) -> Self {
        Self {
            x: base_x,
            y: base_y,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_rad: 0.0,
            opacity: 0.0,
            anchor_x: 0.5,
            anchor_y: 0.5,
        }
    }
}

/// Procedural entrance animation applied during the first quarter of a node's lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntranceKind {
    None,
    FadeIn,
    SlideUp,
    SlideLeft,
    PopSpring,
    WipeRight,
}

/// Procedural exit animation applied during the final quarter of a node's lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExitKind {
    None,
    FadeOut,
    SlideDown,
    SlideRight,
    ShrinkOut,
}

/// Single timed node on a pure-time choreography track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChoreographyNode {
    pub id: String,
    pub start_frame: u64,
    pub duration_frames: u64,
    pub base_x: f32,
    pub base_y: f32,
    pub curve: MotionCurve,
    pub entrance: EntranceKind,
    pub exit: ExitKind,
    pub safe_zone_clamp: bool,
}

/// Ordered collection of choreography nodes evaluated purely by timestamp.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChoreographyTrack {
    pub fps: u32,
    pub total_frames: u64,
    pub is_vertical: bool,
    pub nodes: Vec<ChoreographyNode>,
}

/// Sampled contact-sheet snapshot emitted by [`sample_contact_sheet`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContactSheetFrame {
    pub sample_index: usize,
    pub time_sec: f64,
    pub frame_index: u64,
    pub active_node_count: usize,
    pub all_within_safe_zone: bool,
    pub transforms: Vec<(String, Transform2D)>,
}

fn finish_track(fps: u32, is_vertical: bool, nodes: Vec<ChoreographyNode>) -> ChoreographyTrack {
    let total_frames = nodes
        .iter()
        .map(|n| n.start_frame.saturating_add(n.duration_frames))
        .max()
        .unwrap_or(0);
    ChoreographyTrack { fps, total_frames, is_vertical, nodes }
}

/// Schedules `nodes` sequentially with `gap_frames` between each node.
#[must_use]
pub fn sequence(
    fps: u32,
    is_vertical: bool,
    mut nodes: Vec<ChoreographyNode>,
    gap_frames: u64,
) -> ChoreographyTrack {
    let mut cursor = 0_u64;
    for node in &mut nodes {
        node.start_frame = cursor;
        cursor = cursor.saturating_add(node.duration_frames).saturating_add(gap_frames);
    }
    finish_track(fps, is_vertical, nodes)
}

/// Schedules `nodes` starting `step_frames` apart from frame 0.
#[must_use]
pub fn stagger(
    fps: u32,
    is_vertical: bool,
    mut nodes: Vec<ChoreographyNode>,
    step_frames: u64,
) -> ChoreographyTrack {
    for (idx, node) in nodes.iter_mut().enumerate() {
        node.start_frame = (idx as u64).saturating_mul(step_frames);
    }
    finish_track(fps, is_vertical, nodes)
}

/// Schedules all `nodes` to begin concurrently at frame 0.
#[must_use]
pub fn parallel(fps: u32, is_vertical: bool, mut nodes: Vec<ChoreographyNode>) -> ChoreographyTrack {
    for node in &mut nodes {
        node.start_frame = 0;
    }
    finish_track(fps, is_vertical, nodes)
}

/// Pure-time evaluator: computes `node`'s exact [`Transform2D`] solely from `time_sec`.
pub fn evaluate_node_at_time(
    node: &ChoreographyNode,
    time_sec: f64,
    fps: u32,
    is_vertical: bool,
) -> Code2VideoResult<Transform2D> {
    if !time_sec.is_finite() {
        return Err(Code2VideoError::InvalidTiming {
            reason: "evaluation time_sec must be finite",
        });
    }
    if fps == 0 || fps > 240 {
        return Err(Code2VideoError::InvalidTiming {
            reason: "fps must be in 1..=240",
        });
    }
    if !node.base_x.is_finite() || !node.base_y.is_finite() {
        return Err(Code2VideoError::InvalidElement {
            element_id: node.id.clone(),
            reason: "choreography node base coordinates must be finite",
        });
    }
    node.curve.validate()?;

    let start_sec = node.start_frame as f64 / f64::from(fps);
    let dur_sec = node.duration_frames.max(1) as f64 / f64::from(fps);
    let mut tf = Transform2D::hidden_at(node.base_x, node.base_y);

    if time_sec >= start_sec && time_sec < start_sec + dur_sec {
        let raw_t = ((time_sec - start_sec) / dur_sec).clamp(0.0, 1.0) as f32;
        tf.opacity = 1.0;

        let p_in = node.curve.evaluate((raw_t / PHASE_FRACTION).clamp(0.0, 1.0))?;
        match node.entrance {
            EntranceKind::None => {}
            EntranceKind::FadeIn => tf.opacity *= p_in.clamp(0.0, 1.0),
            EntranceKind::SlideUp => {
                tf.y += (1.0 - p_in) * SLIDE_OFFSET_NORM;
                tf.opacity *= p_in.clamp(0.0, 1.0);
            }
            EntranceKind::SlideLeft => {
                tf.x += (1.0 - p_in) * SLIDE_OFFSET_NORM;
                tf.opacity *= p_in.clamp(0.0, 1.0);
            }
            EntranceKind::PopSpring => {
                let s = 0.25 + 0.75 * p_in;
                tf.scale_x = s;
                tf.scale_y = s;
                tf.opacity *= p_in.clamp(0.0, 1.0);
            }
            EntranceKind::WipeRight => {
                tf.scale_x = p_in.clamp(0.0, 1.25);
                tf.anchor_x = 0.0;
                tf.opacity *= p_in.clamp(0.0, 1.0);
            }
        }

        if raw_t > 1.0 - PHASE_FRACTION {
            let u_out = ((raw_t - (1.0 - PHASE_FRACTION)) / PHASE_FRACTION).clamp(0.0, 1.0);
            let p_out = node.curve.evaluate(u_out)?;
            let remain = (1.0 - p_out).clamp(0.0, 1.0);
            match node.exit {
                ExitKind::None => {}
                ExitKind::FadeOut => tf.opacity *= remain,
                ExitKind::SlideDown => {
                    tf.y += p_out * SLIDE_OFFSET_NORM;
                    tf.opacity *= remain;
                }
                ExitKind::SlideRight => {
                    tf.x += p_out * SLIDE_OFFSET_NORM;
                    tf.opacity *= remain;
                }
                ExitKind::ShrinkOut => {
                    tf.scale_x *= remain;
                    tf.scale_y *= remain;
                    tf.opacity *= remain;
                }
            }
        }
    }

    if is_vertical && node.safe_zone_clamp {
        tf.x = tf.x.clamp(VROLL_SAFE_X_MIN, VROLL_SAFE_X_MAX);
        tf.y = tf.y.clamp(VROLL_SAFE_Y_MIN, VROLL_SAFE_Y_MAX);
    }
    Ok(tf)
}

/// Evaluates `track` at each timestamp in `sample_times_sec` for stills-first QA inspection.
pub fn sample_contact_sheet(
    track: &ChoreographyTrack,
    sample_times_sec: &[f64],
) -> Code2VideoResult<Vec<ContactSheetFrame>> {
    if track.fps == 0 || track.fps > 240 {
        return Err(Code2VideoError::InvalidTiming {
            reason: "fps must be in 1..=240",
        });
    }
    let mut frames = Vec::with_capacity(sample_times_sec.len());
    for (sample_index, &time_sec) in sample_times_sec.iter().enumerate() {
        if !time_sec.is_finite() {
            return Err(Code2VideoError::InvalidTiming {
                reason: "contact-sheet sample time must be finite",
            });
        }
        let frame_index = (time_sec.max(0.0) * f64::from(track.fps)).floor() as u64;
        let mut active_node_count = 0_usize;
        let mut all_within_safe_zone = true;
        let mut transforms = Vec::with_capacity(track.nodes.len());

        for node in &track.nodes {
            let tf = evaluate_node_at_time(node, time_sec, track.fps, track.is_vertical)?;
            if tf.opacity > 0.0 {
                active_node_count += 1;
                if track.is_vertical && !is_within_vroll_safe_zone(tf.x, tf.y) {
                    all_within_safe_zone = false;
                }
            }
            transforms.push((node.id.clone(), tf));
        }

        frames.push(ContactSheetFrame {
            sample_index,
            time_sec,
            frame_index,
            active_node_count,
            all_within_safe_zone,
            transforms,
        });
    }
    Ok(frames)
}

#[inline]
fn is_within_vroll_safe_zone(x: f32, y: f32) -> bool {
    (VROLL_SAFE_X_MIN - SAFE_ZONE_EPS..=VROLL_SAFE_X_MAX + SAFE_ZONE_EPS).contains(&x)
        && (VROLL_SAFE_Y_MIN - SAFE_ZONE_EPS..=VROLL_SAFE_Y_MAX + SAFE_ZONE_EPS).contains(&y)
}
