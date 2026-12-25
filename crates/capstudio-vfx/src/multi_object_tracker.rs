// SPDX-License-Identifier: Apache-2.0

//! Kalman-filtered multi-object bounding-box tracker, callout anchor export,
//! and inner-feathered privacy blur (Pixelate / BoxBlur) for M27.2.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::kalman_math::{
    KalmanBBoxState, LUMA_HIST_BINS, bbox_iou_cxcywh, bhattacharyya_coeff, extract_luma_hist16,
};

/// Maximum supported frame dimension (8K ceiling).
pub const MAX_TRACKER_DIM: u32 = 8192;
/// Maximum simultaneous active tracks maintained by the tracker.
pub const MAX_TRACKS: usize = 256;
/// Maximum detections accepted in a single `step` call.
pub const MAX_DETECTIONS_PER_FRAME: usize = 256;
/// Maximum pixelation block size in pixels for privacy blur.
pub const MAX_PRIVACY_BLOCK_PX: u32 = 128;
/// Maximum inner feather width in pixels for privacy blur.
pub const MAX_PRIVACY_FEATHER_PX: u32 = 64;

/// Axis-aligned 2D bounding box in pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BBox2D {
    /// Left edge X coordinate in pixels.
    pub x: f64,
    /// Top edge Y coordinate in pixels.
    pub y: f64,
    /// Box width in pixels (must be > 0).
    pub width: f64,
    /// Box height in pixels (must be > 0).
    pub height: f64,
}

impl BBox2D {
    /// Converts `[x, y, width, height]` to center-size `[cx, cy, w, h]`.
    #[inline]
    #[must_use]
    pub fn to_cxcywh(self) -> [f64; 4] {
        [self.x + 0.5 * self.width, self.y + 0.5 * self.height, self.width, self.height]
    }
    /// Creates a `BBox2D` from center-size `[cx, cy, w, h]`.
    #[inline]
    #[must_use]
    pub fn from_cxcywh(v: [f64; 4]) -> Self {
        let (w, h) = (v[2].max(1.0), v[3].max(1.0));
        Self { x: v[0] - 0.5 * w, y: v[1] - 0.5 * h, width: w, height: h }
    }
    fn validate(self, reason: &'static str) -> VfxResult<()> {
        if !self.x.is_finite()
            || !self.y.is_finite()
            || !self.width.is_finite()
            || !self.height.is_finite()
            || self.width <= 0.0
            || self.height <= 0.0
        {
            return Err(VfxError::InvalidMotionTrack { reason });
        }
        Ok(())
    }
    fn clamp_bounds(self, fw: u32, fh: u32) -> (u32, u32, u32, u32) {
        let x0 = self.x.floor().clamp(0.0, fw as f64) as u32;
        let y0 = self.y.floor().clamp(0.0, fh as f64) as u32;
        let x1 = (self.x + self.width).ceil().clamp(0.0, fw as f64) as u32;
        let y1 = (self.y + self.height).ceil().clamp(0.0, fh as f64) as u32;
        (x0, y0, x1, y1)
    }
}

/// Lifecycle state of a tracked object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackLifecycle {
    /// Newly created track awaiting `min_confirm_hits`.
    Tentative,
    /// Established track meeting `min_confirm_hits`.
    Confirmed,
    /// Track currently coasting without a recent detection match.
    Lost,
}

/// Single object detection fed into [`MultiObjectTracker::step`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Detection {
    /// Bounding box in frame pixel coordinates.
    pub bbox: BBox2D,
    /// Detector confidence score in `[0.0, 1.0]`.
    pub confidence: f64,
    /// Optional semantic class identifier.
    pub class_id: u32,
}

/// Configuration parameters for [`MultiObjectTracker`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiObjectTrackerConfig {
    /// Minimum IoU/combined association score required to match a detection to a track.
    pub iou_threshold: f64,
    /// Weight given to luma histogram Bhattacharyya similarity when frame pixels are provided.
    pub appearance_weight: f64,
    /// Maximum consecutive missed frames before a track is pruned.
    pub max_missed_frames: u32,
    /// Consecutive hits required to promote a `Tentative` track to `Confirmed`.
    pub min_confirm_hits: u32,
    /// Kalman position process noise variance.
    pub process_noise_pos: f64,
    /// Kalman velocity process noise variance.
    pub process_noise_vel: f64,
    /// Kalman measurement noise variance.
    pub measurement_noise: f64,
}

impl Default for MultiObjectTrackerConfig {
    fn default() -> Self {
        Self {
            iou_threshold: 0.2, appearance_weight: 0.25, max_missed_frames: 10,
            min_confirm_hits: 2, process_noise_pos: 1.0, process_noise_vel: 0.5, measurement_noise: 2.0,
        }
    }
}

impl MultiObjectTrackerConfig {
    /// Validates all tracker hyperparameters against finite safe bounds.
    pub fn validate(&self) -> VfxResult<()> {
        if !self.iou_threshold.is_finite() || !(0.0..=1.0).contains(&self.iou_threshold) {
            return Err(VfxError::InvalidConfig { reason: "iou_threshold must be in [0.0, 1.0]" });
        }
        if !self.appearance_weight.is_finite() || !(0.0..=1.0).contains(&self.appearance_weight) {
            return Err(VfxError::InvalidConfig { reason: "appearance_weight must be in [0.0, 1.0]" });
        }
        if self.min_confirm_hits == 0 {
            return Err(VfxError::InvalidConfig { reason: "min_confirm_hits must be >= 1" });
        }
        if !self.process_noise_pos.is_finite() || self.process_noise_pos <= 0.0
            || !self.process_noise_vel.is_finite() || self.process_noise_vel <= 0.0
            || !self.measurement_noise.is_finite() || self.measurement_noise <= 0.0
        {
            return Err(VfxError::InvalidConfig { reason: "Kalman noise variances must be > 0.0" });
        }
        Ok(())
    }
}

/// Public snapshot of a tracked object returned by [`MultiObjectTracker::step`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackedObjectState {
    /// Stable monotonic track identifier.
    pub track_id: u64,
    /// Associated class identifier.
    pub class_id: u32,
    /// Current lifecycle state.
    pub lifecycle: TrackLifecycle,
    /// Smoothed bounding box in pixel coordinates.
    pub bbox: BBox2D,
    /// Estimated center velocity `(vx, vy)` in pixels per frame.
    pub velocity_xy: [f64; 2],
    /// Most recent detection confidence (or decayed during coasting).
    pub confidence: f64,
    /// Total frames since track creation.
    pub age_frames: u64,
    /// Total matched detection hits.
    pub hits: u64,
    /// Consecutive frames missed since the last matched detection.
    pub missed_frames: u32,
}

/// Normalized callout/graphics pin anchor derived from a tracked object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalloutAnchor {
    /// Stable monotonic track identifier.
    pub track_id: u64,
    /// Associated class identifier.
    pub class_id: u32,
    /// Track lifecycle at export time.
    pub lifecycle: TrackLifecycle,
    /// Normalized box center X coordinate in `[0.0, 1.0]`.
    pub norm_cx: f64,
    /// Normalized box center Y coordinate in `[0.0, 1.0]`.
    pub norm_cy: f64,
    /// Normalized box width in `[0.0, 1.0]`.
    pub norm_width: f64,
    /// Normalized box height in `[0.0, 1.0]`.
    pub norm_height: f64,
    /// Confidence associated with the anchor.
    pub confidence: f64,
}

/// Privacy redaction filter mode applied inside tracked bounding boxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyBlurMode {
    /// Mosaic pixelation averaging over `block_size_px x block_size_px` tiles.
    Pixelate {
        /// Tile size in pixels (`[1, 128]`).
        block_size_px: u32,
    },
    /// Box blur averaging over `radius_px` neighborhood.
    BoxBlur {
        /// Neighborhood radius in pixels (`[1, 128]`).
        radius_px: u32,
    },
}

/// Configuration for [`apply_privacy_blur_to_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrivacyBlurConfig {
    /// Redaction filter mode (`Pixelate` or `BoxBlur`).
    pub mode: PrivacyBlurMode,
    /// Inner feather ramp width in pixels strictly inside the box boundary (`[0, 64]`).
    pub feather_px: u32,
    /// Blend strength in `[0.0, 1.0]`.
    pub strength: f64,
}

impl Default for PrivacyBlurConfig {
    fn default() -> Self {
        Self { mode: PrivacyBlurMode::Pixelate { block_size_px: 12 }, feather_px: 0, strength: 1.0 }
    }
}

struct InternalTrack {
    track_id: u64,
    class_id: u32,
    lifecycle: TrackLifecycle,
    kf: KalmanBBoxState,
    confidence: f64,
    age_frames: u64,
    hits: u64,
    missed_frames: u32,
    hist: Option<[f64; LUMA_HIST_BINS]>,
}

/// Deterministic Kalman-filtered multi-object bounding-box tracker.
pub struct MultiObjectTracker {
    config: MultiObjectTrackerConfig,
    next_track_id: u64,
    last_frame_index: Option<u64>,
    tracks: Vec<InternalTrack>,
}

impl MultiObjectTracker {
    /// Creates a new tracker with validated configuration.
    pub fn new(config: MultiObjectTrackerConfig) -> VfxResult<Self> {
        config.validate()?;
        Ok(Self { config, next_track_id: 1, last_frame_index: None, tracks: Vec::new() })
    }

    /// Advances all tracks to `frame_index`, performing deterministic greedy matching
    /// `(-score, track_id, det_idx)` with optional 16-bin luma appearance similarity.
    pub fn step(
        &mut self,
        frame_index: u64,
        detections: &[Detection],
        frame_rgba8: Option<(&[u8], u32, u32)>,
    ) -> VfxResult<Vec<TrackedObjectState>> {
        if detections.len() > MAX_DETECTIONS_PER_FRAME {
            return Err(VfxError::InvalidMotionTrack { reason: "detections exceed MAX_DETECTIONS_PER_FRAME" });
        }
        if let Some((buf, w, h)) = frame_rgba8 {
            validate_rgba8(buf, w, h)?;
        }
        for det in detections {
            det.bbox.validate("detection bbox must be finite with positive size")?;
            if !det.confidence.is_finite() || !(0.0..=1.0).contains(&det.confidence) {
                return Err(VfxError::InvalidMotionTrack { reason: "confidence must be in [0.0, 1.0]" });
            }
        }
        let dt = match self.last_frame_index {
            Some(prev) if frame_index > prev => (frame_index - prev) as f64,
            Some(prev) if frame_index < prev => {
                return Err(VfxError::InvalidMotionTrack { reason: "frame_index must not decrease" });
            }
            _ => 1.0,
        };
        self.last_frame_index = Some(frame_index);
        for tr in &mut self.tracks {
            tr.kf.predict(dt, self.config.process_noise_pos, self.config.process_noise_vel);
            tr.age_frames += 1;
        }
        let det_hists: Vec<Option<[f64; LUMA_HIST_BINS]>> = detections
            .iter()
            .map(|d| {
                frame_rgba8.map(|(buf, w, h)| {
                    let (x0, y0, x1, y1) = d.bbox.clamp_bounds(w, h);
                    extract_luma_hist16(buf, w, h, x0, y0, x1, y1)
                })
            })
            .collect();

        let mut cands: Vec<(f64, u64, usize, usize)> = Vec::new();
        for (ti, tr) in self.tracks.iter().enumerate() {
            let pred = [tr.kf.x[0], tr.kf.x[1], tr.kf.x[2], tr.kf.x[3]];
            for (di, det) in detections.iter().enumerate() {
                let iou = bbox_iou_cxcywh(pred, det.bbox.to_cxcywh());
                let score = match (tr.hist.as_ref(), det_hists[di].as_ref()) {
                    (Some(th), Some(dh)) if self.config.appearance_weight > 0.0 => {
                        let w = self.config.appearance_weight;
                        (1.0 - w) * iou + w * bhattacharyya_coeff(th, dh)
                    }
                    _ => iou,
                };
                if score >= self.config.iou_threshold && iou > 0.0 {
                    cands.push((score, tr.track_id, ti, di));
                }
            }
        }
        cands.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)).then_with(|| a.3.cmp(&b.3)));

        let (mut t_used, mut d_used) = (vec![false; self.tracks.len()], vec![false; detections.len()]);
        for (_, _, ti, di) in cands {
            if t_used[ti] || d_used[di] {
                continue;
            }
            (t_used[ti], d_used[di]) = (true, true);
            let (tr, det) = (&mut self.tracks[ti], &detections[di]);
            tr.kf.update(det.bbox.to_cxcywh(), self.config.measurement_noise)?;
            tr.class_id = det.class_id;
            tr.confidence = det.confidence;
            tr.hits += 1;
            tr.missed_frames = 0;
            if tr.hits >= u64::from(self.config.min_confirm_hits) {
                tr.lifecycle = TrackLifecycle::Confirmed;
            }
            if let Some(dh) = det_hists[di] {
                tr.hist = Some(dh);
            }
        }
        for (ti, tr) in self.tracks.iter_mut().enumerate() {
            if !t_used[ti] {
                tr.missed_frames += 1;
                tr.confidence *= 0.9;
                if tr.lifecycle == TrackLifecycle::Confirmed {
                    tr.lifecycle = TrackLifecycle::Lost;
                }
            }
        }
        self.tracks.retain(|tr| tr.missed_frames <= self.config.max_missed_frames);

        for (di, det) in detections.iter().enumerate() {
            if d_used[di] || self.tracks.len() >= MAX_TRACKS {
                continue;
            }
            let c = det.bbox.to_cxcywh();
            let lifecycle = if self.config.min_confirm_hits <= 1 {
                TrackLifecycle::Confirmed
            } else {
                TrackLifecycle::Tentative
            };
            let track_id = self.next_track_id;
            self.next_track_id += 1;
            self.tracks.push(InternalTrack {
                track_id, class_id: det.class_id, lifecycle,
                kf: KalmanBBoxState::new(c[0], c[1], c[2], c[3], 10.0, 25.0),
                confidence: det.confidence, age_frames: 1, hits: 1, missed_frames: 0, hist: det_hists[di],
            });
        }
        Ok(self.tracks.iter().map(|t| TrackedObjectState {
            track_id: t.track_id, class_id: t.class_id, lifecycle: t.lifecycle,
            bbox: BBox2D::from_cxcywh([t.kf.x[0], t.kf.x[1], t.kf.x[2], t.kf.x[3]]),
            velocity_xy: [t.kf.x[4], t.kf.x[5]], confidence: t.confidence,
            age_frames: t.age_frames, hits: t.hits, missed_frames: t.missed_frames,
        }).collect())
    }
}

/// Exports normalized `[0.0, 1.0]` callout pin anchors for graphics overlay pinning.
pub fn export_callout_anchors(tracks: &[TrackedObjectState], frame_width: u32, frame_height: u32) -> Result<Vec<CalloutAnchor>, VfxError> {
    if frame_width == 0 || frame_height == 0 || frame_width > MAX_TRACKER_DIM || frame_height > MAX_TRACKER_DIM {
        return Err(VfxError::InvalidConfig { reason: "frame dims must be in [1, MAX_TRACKER_DIM]" });
    }
    let (fw, fh) = (f64::from(frame_width), f64::from(frame_height));
    tracks.iter().map(|tr| {
        tr.bbox.validate("tracked bbox must be finite with positive size")?;
        let c = tr.bbox.to_cxcywh();
        Ok(CalloutAnchor {
            track_id: tr.track_id, class_id: tr.class_id, lifecycle: tr.lifecycle,
            norm_cx: (c[0] / fw).clamp(0.0, 1.0), norm_cy: (c[1] / fh).clamp(0.0, 1.0),
            norm_width: (c[2] / fw).clamp(0.0, 1.0), norm_height: (c[3] / fh).clamp(0.0, 1.0),
            confidence: tr.confidence,
        })
    }).collect()
}

fn validate_rgba8(buf: &[u8], width: u32, height: u32) -> VfxResult<()> {
    if width == 0 || height == 0 || width > MAX_TRACKER_DIM || height > MAX_TRACKER_DIM {
        return Err(VfxError::InvalidConfig { reason: "frame dims must be in [1, MAX_TRACKER_DIM]" });
    }
    let expected = (width as usize).checked_mul(height as usize).and_then(|px| px.checked_mul(4))
        .ok_or(VfxError::InvalidConfig { reason: "buffer length overflow" })?;
    if buf.len() != expected {
        return Err(VfxError::InvalidConfig { reason: "RGBA8 buffer length mismatch" });
    }
    Ok(())
}

/// Applies strictly contained privacy blur (`Pixelate` or `BoxBlur`) with optional inner
/// feathering inside each bounding box. Pixels outside all boxes are left 100% untouched.
pub fn apply_privacy_blur_to_rgba8(
    rgba8: &mut [u8], width: u32, height: u32, boxes: &[BBox2D], config: &PrivacyBlurConfig,
) -> Result<usize, VfxError> {
    validate_rgba8(rgba8, width, height)?;
    if !config.strength.is_finite() || !(0.0..=1.0).contains(&config.strength) {
        return Err(VfxError::InvalidConfig { reason: "strength must be in [0.0, 1.0]" });
    }
    if config.feather_px > MAX_PRIVACY_FEATHER_PX {
        return Err(VfxError::InvalidConfig { reason: "feather_px exceeds MAX_PRIVACY_FEATHER_PX" });
    }
    match config.mode {
        PrivacyBlurMode::Pixelate { block_size_px } if block_size_px == 0 || block_size_px > MAX_PRIVACY_BLOCK_PX => {
            return Err(VfxError::InvalidConfig { reason: "block_size_px must be in [1, MAX_PRIVACY_BLOCK_PX]" });
        }
        PrivacyBlurMode::BoxBlur { radius_px } if radius_px == 0 || radius_px > MAX_PRIVACY_BLOCK_PX => {
            return Err(VfxError::InvalidConfig { reason: "radius_px must be in [1, MAX_PRIVACY_BLOCK_PX]" });
        }
        _ => {}
    }
    if config.strength == 0.0 || boxes.is_empty() { return Ok(0); }
    let (snapshot, w, mut touched) = (rgba8.to_vec(), width as usize, 0_usize);
    for b in boxes {
        b.validate("privacy blur box must be finite with positive size")?;
        let (x0, y0, x1, y1) = b.clamp_bounds(width, height);
        if x0 >= x1 || y0 >= y1 { continue; }
        let feather = config.feather_px as f64;
        for y in y0..y1 {
            for x in x0..x1 {
                let weight = if feather > 0.0 {
                    let d = (x - x0).min(x1 - 1 - x).min((y - y0).min(y1 - 1 - y)) as f64;
                    ((d + 1.0) / feather).clamp(0.0, 1.0) * config.strength
                } else { config.strength };
                let avg = match config.mode {
                    PrivacyBlurMode::Pixelate { block_size_px } => {
                        let (bx0, by0) = (x0 + ((x - x0) / block_size_px) * block_size_px, y0 + ((y - y0) / block_size_px) * block_size_px);
                        sample_box_mean(&snapshot, w, bx0, by0, (bx0 + block_size_px).min(x1), (by0 + block_size_px).min(y1))
                    }
                    PrivacyBlurMode::BoxBlur { radius_px } => sample_box_mean(
                        &snapshot, w, x.saturating_sub(radius_px).max(x0), y.saturating_sub(radius_px).max(y0),
                        (x + radius_px + 1).min(x1), (y + radius_px + 1).min(y1),
                    ),
                };
                let idx = (y as usize * w + x as usize) * 4;
                for c in 0..3 {
                    let orig = f64::from(snapshot[idx + c]);
                    rgba8[idx + c] = (orig + (avg[c] - orig) * weight).round().clamp(0.0, 255.0) as u8;
                }
                touched += 1;
            }
        }
    }
    Ok(touched)
}

fn sample_box_mean(buf: &[u8], w: usize, x0: u32, y0: u32, x1: u32, y1: u32) -> [f64; 3] {
    let (mut sum, mut count) = ([0.0_f64; 3], 0.0_f64);
    for sy in y0..y1 {
        let base = sy as usize * w;
        for sx in x0..x1 {
            let idx = (base + sx as usize) * 4;
            for c in 0..3 { sum[c] += f64::from(buf[idx + c]); }
            count += 1.0;
        }
    }
    if count > 0.0 { [sum[0] / count, sum[1] / count, sum[2] / count] } else { [0.0; 3] }
}
