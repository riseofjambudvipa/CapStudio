// SPDX-License-Identifier: Apache-2.0

//! Dual-tier `<128 MiB` NV12 zero-copy 4K60 scrubbing frame-cache ring with
//! generation-fenced GPU submission eviction across all 6 CapStudio platforms.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};
pub use crate::frame_cache_types::{
    COMBINED_DUAL_TIER_TARGET_BYTES, FRAME_CACHE_HARD_CAP_BYTES, FrameCacheKey,
    FrameCachePixelFormat, FrameCacheTier, MAX_CACHE_FRAME_HEIGHT, MAX_CACHE_FRAME_WIDTH,
    PLAYBACK_4K_MAX_SLOTS, PROXY_540P_NV12_FRAME_BYTES, PlatformDecodeHandle,
    SCRUB_540P_MAX_SLOTS, SCRUB_FAST_VELOCITY_THRESHOLD, ScrubDecision, ScrubMode,
    UHD_4K_NV12_FRAME_BYTES, evaluate_scrub_velocity, validate_nv12_dimensions,
};

/// Active cached GPU frame entry guarded by surface generation and submission fences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedGpuFrame {
    /// Rational-time key identifying this frame.
    pub key: FrameCacheKey,
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Biplanar NV12/P010 pixel format.
    pub format: FrameCachePixelFormat,
    /// Exact VRAM/RAM footprint in bytes.
    pub byte_size: usize,
    /// Native zero-copy GPU handle or software NV12 staging handle.
    pub handle: PlatformDecodeHandle,
    /// Surface generation counter active when this frame was admitted.
    pub generation: u64,
    /// Highest `wgpu::SubmissionIndex` that sampled this frame.
    pub last_submission_id: u64,
    /// Monotonic LRU access tick.
    pub access_tick: u64,
    /// Timeline frame index used to protect `[playhead - 2, playhead + 5]` during eviction.
    pub frame_index: i64,
    /// Whether this frame is a GOP I-frame keyframe.
    pub is_keyframe: bool,
}

/// Descriptor for an evicted frame returned to the OS adapter for safe native handle release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvictedGpuFrame {
    /// Key of the evicted frame.
    pub key: FrameCacheKey,
    /// Native OS handle to release (`CVPixelBufferRelease`, `CloseHandle`, `close(fd)`, etc.).
    pub handle: PlatformDecodeHandle,
    /// Byte footprint reclaimed once released.
    pub byte_size: usize,
    /// Surface generation at admission time.
    pub generation: u64,
    /// Submission index that had to complete before release.
    pub last_submission_id: u64,
}

/// Telemetry snapshot for the bounded dual-tier NV12 frame-cache ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameCacheStats {
    /// Current active bytes across both tiers.
    pub active_bytes: usize,
    /// Bytes held by evicted frames awaiting GPU submission fence completion.
    pub pending_release_bytes: usize,
    /// Hard VRAM ceiling in bytes (`<= 128 MiB`).
    pub hard_cap_bytes: usize,
    /// Active 4K playback slots occupied.
    pub playback_4k_slots: usize,
    /// Active 540p scrub-proxy slots occupied.
    pub scrub_540p_slots: usize,
    /// Number of evicted frames still awaiting GPU fence completion.
    pub pending_release_count: usize,
    /// Current surface generation fence.
    pub current_generation: u64,
    /// Highest GPU submission index confirmed complete.
    pub completed_submission_id: u64,
    /// Cumulative cache hits.
    pub hits: u64,
    /// Cumulative cache misses.
    pub misses: u64,
    /// Cumulative evictions.
    pub evictions: u64,
}

/// Admission payload for inserting a decoded frame into [`Nv12FrameCacheRing`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameAdmissionRequest {
    /// Rational-time key and tier.
    pub key: FrameCacheKey,
    /// Even frame width in pixels.
    pub width: u32,
    /// Even frame height in pixels.
    pub height: u32,
    /// NV12 or P010 biplanar pixel format.
    pub format: FrameCachePixelFormat,
    /// Validated zero-copy or software staging handle.
    pub handle: PlatformDecodeHandle,
    /// Timeline frame index for playback window protection.
    pub frame_index: i64,
    /// Whether this frame is a GOP I-frame.
    pub is_keyframe: bool,
    /// Initial GPU submission index referencing this frame (`0` if not yet submitted).
    pub submission_id: u64,
}

/// Dual-tier `<128 MiB` bounded LRU GPU frame-cache ring with generation & submission fencing.
#[derive(Debug, Clone)]
pub struct Nv12FrameCacheRing {
    hard_cap_bytes: usize,
    playback_max_slots: usize,
    scrub_max_slots: usize,
    entries: Vec<CachedGpuFrame>,
    pending_releases: Vec<EvictedGpuFrame>,
    active_bytes: usize,
    pending_release_bytes: usize,
    current_generation: u64,
    completed_submission_id: u64,
    tick: u64,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl Default for Nv12FrameCacheRing {
    fn default() -> Self {
        Self::new_dual_tier_128mib()
    }
}

impl Nv12FrameCacheRing {
    /// Creates the canonical `128 MiB`-capped dual-tier ring (`8x` 4K + `32x` 540p = `118.65 MiB`).
    #[must_use]
    pub fn new_dual_tier_128mib() -> Self {
        Self {
            hard_cap_bytes: FRAME_CACHE_HARD_CAP_BYTES,
            playback_max_slots: PLAYBACK_4K_MAX_SLOTS,
            scrub_max_slots: SCRUB_540P_MAX_SLOTS,
            entries: Vec::with_capacity(PLAYBACK_4K_MAX_SLOTS + SCRUB_540P_MAX_SLOTS),
            pending_releases: Vec::new(),
            active_bytes: 0,
            pending_release_bytes: 0,
            current_generation: 1,
            completed_submission_id: 0,
            tick: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    /// Creates a custom-capped ring, rejecting caps above `128 MiB` or zero slot counts.
    pub fn with_limits(
        hard_cap_bytes: usize,
        playback_max_slots: usize,
        scrub_max_slots: usize,
    ) -> RenderResult<Self> {
        if hard_cap_bytes == 0 || hard_cap_bytes > FRAME_CACHE_HARD_CAP_BYTES {
            return Err(RenderError::BudgetExceeded {
                required_bytes: hard_cap_bytes as u64,
                limit_bytes: FRAME_CACHE_HARD_CAP_BYTES as u64,
            });
        }
        const MAX_SLOTS_PER_TIER: usize = 4_096;
        if playback_max_slots == 0
            || scrub_max_slots == 0
            || playback_max_slots > MAX_SLOTS_PER_TIER
            || scrub_max_slots > MAX_SLOTS_PER_TIER
        {
            return Err(RenderError::InvalidArgument(
                "playback_max_slots and scrub_max_slots must be in 1..=4096".to_string(),
            ));
        }
        let total_slots = playback_max_slots
            .checked_add(scrub_max_slots)
            .ok_or_else(|| RenderError::InvalidArgument("frame cache slot count overflow".to_string()))?;
        Ok(Self {
            hard_cap_bytes,
            playback_max_slots,
            scrub_max_slots,
            entries: Vec::with_capacity(total_slots),
            pending_releases: Vec::new(),
            active_bytes: 0,
            pending_release_bytes: 0,
            current_generation: 1,
            completed_submission_id: 0,
            tick: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        })
    }

    /// Admits a decoded NV12/P010 frame, evicting LRU entries outside `[playhead - 2, playhead + 5]`
    /// to stay strictly within `hard_cap_bytes` and tier slot limits.
    pub fn admit(
        &mut self,
        req: FrameAdmissionRequest,
        playhead_frame: i64,
    ) -> RenderResult<Vec<EvictedGpuFrame>> {
        req.handle.validate()?;
        let byte_size = req.format.frame_bytes(req.width, req.height)?;
        if byte_size > self.hard_cap_bytes {
            return Err(RenderError::BudgetExceeded {
                required_bytes: byte_size as u64,
                limit_bytes: self.hard_cap_bytes as u64,
            });
        }

        let mut ready_to_release = Vec::new();
        if let Some(existing_idx) = self.entries.iter().position(|e| e.key == req.key) {
            let old = self.entries.swap_remove(existing_idx);
            self.active_bytes = self.active_bytes.saturating_sub(old.byte_size);
            self.route_evicted(old, &mut ready_to_release);
        }

        let tier_cap = self.tier_slot_cap(req.key.tier);
        while self.tier_count(req.key.tier) >= tier_cap {
            if !self.evict_one(Some(req.key.tier), playhead_frame, &mut ready_to_release) {
                break;
            }
        }

        while self.active_bytes.saturating_add(byte_size) > self.hard_cap_bytes {
            if !self.evict_one(None, playhead_frame, &mut ready_to_release) {
                return Err(RenderError::BudgetExceeded {
                    required_bytes: self.active_bytes.saturating_add(byte_size) as u64,
                    limit_bytes: self.hard_cap_bytes as u64,
                });
            }
        }

        self.tick = self.tick.saturating_add(1);
        self.entries.push(CachedGpuFrame {
            key: req.key,
            width: req.width,
            height: req.height,
            format: req.format,
            byte_size,
            handle: req.handle,
            generation: self.current_generation,
            last_submission_id: req.submission_id,
            access_tick: self.tick,
            frame_index: req.frame_index,
            is_keyframe: req.is_keyframe,
        });
        self.active_bytes = self.active_bytes.saturating_add(byte_size);
        Ok(ready_to_release)
    }

    /// Looks up a cached frame, updates its LRU tick and `last_submission_id` fence, and returns it.
    pub fn lookup(&mut self, key: &FrameCacheKey, submission_id: u64) -> Option<&CachedGpuFrame> {
        let idx = self
            .entries
            .iter()
            .position(|e| &e.key == key && e.generation == self.current_generation);
        match idx {
            Some(i) => {
                self.hits = self.hits.saturating_add(1);
                self.tick = self.tick.saturating_add(1);
                let entry = &mut self.entries[i];
                entry.access_tick = self.tick;
                if submission_id > entry.last_submission_id {
                    entry.last_submission_id = submission_id;
                }
                Some(&self.entries[i])
            }
            None => {
                self.misses = self.misses.saturating_add(1);
                None
            }
        }
    }

    /// Advances the completed GPU submission fence and returns all evicted frames safe to release.
    pub fn mark_gpu_submission_complete(&mut self, submission_id: u64) -> Vec<EvictedGpuFrame> {
        if submission_id > self.completed_submission_id {
            self.completed_submission_id = submission_id;
        }
        let mut ready = Vec::new();
        let mut still_pending = Vec::with_capacity(self.pending_releases.len());
        let mut next_pending_bytes = 0_usize;
        for evicted in self.pending_releases.drain(..) {
            if evicted.last_submission_id <= self.completed_submission_id {
                ready.push(evicted);
            } else {
                next_pending_bytes = next_pending_bytes.saturating_add(evicted.byte_size);
                still_pending.push(evicted);
            }
        }
        self.pending_releases = still_pending;
        self.pending_release_bytes = next_pending_bytes;
        ready
    }

    /// Bumps the surface generation fence and drains all stale entries through the release gate.
    pub fn invalidate_generation(&mut self) -> (u64, Vec<EvictedGpuFrame>) {
        self.current_generation = self.current_generation.saturating_add(1);
        let mut ready = Vec::new();
        let stale = std::mem::take(&mut self.entries);
        self.active_bytes = 0;
        for entry in stale {
            self.route_evicted(entry, &mut ready);
        }
        (self.current_generation, ready)
    }

    /// Returns a telemetry snapshot of memory usage, slot occupancy, and hit/miss counters.
    #[must_use]
    pub fn stats(&self) -> FrameCacheStats {
        FrameCacheStats {
            active_bytes: self.active_bytes,
            pending_release_bytes: self.pending_release_bytes,
            hard_cap_bytes: self.hard_cap_bytes,
            playback_4k_slots: self.tier_count(FrameCacheTier::Playback4k),
            scrub_540p_slots: self.tier_count(FrameCacheTier::ScrubProxy540p),
            pending_release_count: self.pending_releases.len(),
            current_generation: self.current_generation,
            completed_submission_id: self.completed_submission_id,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
        }
    }

    fn tier_slot_cap(&self, tier: FrameCacheTier) -> usize {
        match tier {
            FrameCacheTier::Playback4k => self.playback_max_slots,
            FrameCacheTier::ScrubProxy540p => self.scrub_max_slots,
        }
    }

    fn tier_count(&self, tier: FrameCacheTier) -> usize {
        self.entries.iter().filter(|e| e.key.tier == tier).count()
    }

    fn evict_one(
        &mut self,
        only_tier: Option<FrameCacheTier>,
        playhead_frame: i64,
        ready: &mut Vec<EvictedGpuFrame>,
    ) -> bool {
        let win_start = playhead_frame.saturating_sub(2);
        let win_end = playhead_frame.saturating_add(5);
        let pick = |allow_protected: bool| -> Option<usize> {
            self.entries
                .iter()
                .enumerate()
                .filter(|(_, e)| only_tier.is_none_or(|t| e.key.tier == t))
                .filter(|(_, e)| {
                    allow_protected
                        || e.key.tier != FrameCacheTier::Playback4k
                        || e.frame_index < win_start
                        || e.frame_index > win_end
                })
                .min_by_key(|(_, e)| e.access_tick)
                .map(|(idx, _)| idx)
        };
        let victim_idx = pick(false).or_else(|| pick(true));
        if let Some(idx) = victim_idx {
            let old = self.entries.swap_remove(idx);
            self.active_bytes = self.active_bytes.saturating_sub(old.byte_size);
            self.route_evicted(old, ready);
            true
        } else {
            false
        }
    }

    fn route_evicted(&mut self, entry: CachedGpuFrame, ready: &mut Vec<EvictedGpuFrame>) {
        self.evictions = self.evictions.saturating_add(1);
        let evicted = EvictedGpuFrame {
            key: entry.key,
            handle: entry.handle,
            byte_size: entry.byte_size,
            generation: entry.generation,
            last_submission_id: entry.last_submission_id,
        };
        if evicted.last_submission_id <= self.completed_submission_id {
            ready.push(evicted);
        } else {
            self.pending_release_bytes =
                self.pending_release_bytes.saturating_add(evicted.byte_size);
            self.pending_releases.push(evicted);
        }
    }
}
