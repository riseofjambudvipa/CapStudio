// SPDX-License-Identifier: Apache-2.0

//! `#![no_std]`-compatible guest ABI SDK for building sandboxed `.vskill` WebAssembly
//! plugins targeting CapStudio's 6-platform `wasmi` runtime (`capstudio-plugin-wasm`).
//!
//! Enforces deny-by-default capabilities (zero network, zero filesystem, zero WASI)
//! and deterministic host metric logging via `capstudio::log_metric`.

#![no_std]
#![deny(clippy::all)]
#![deny(missing_docs)]

/// Current `.vskill` guest ABI version expected by `capstudio-plugin-wasm`.
pub const ABI_VERSION: u32 = 1;

/// Host import module name exposed by `capstudio-plugin-wasm`.
pub const HOST_MODULE_CAPSTUDIO: &str = "capstudio";

/// Host telemetry function name exposed by `capstudio-plugin-wasm`.
pub const HOST_FN_LOG_METRIC: &str = "log_metric";

/// Default deterministic fuel budget allocated by the host sandbox (`10,000,000` units).
pub const DEFAULT_FUEL_BUDGET: u64 = 10_000_000;

/// Maximum linear memory cap enforced by the host `ResourceLimiter` (`64 MiB` = `65,536 KiB`).
pub const MAX_LINEAR_MEMORY_KIB: u32 = 65_536;

/// Standard telemetry metric ID: total video frames processed.
pub const METRIC_FRAMES_PROCESSED: u32 = 1;

/// Standard telemetry metric ID: total caption words styled.
pub const METRIC_WORDS_STYLED: u32 = 2;

/// Standard telemetry metric ID: audio peak level in milli-dBFS.
pub const METRIC_AUDIO_PEAK_MILLIDB: u32 = 3;

/// Standard telemetry metric ID: deterministic fuel checkpoint counter.
pub const METRIC_FUEL_CHECKPOINT: u32 = 4;

/// Bitmask flags describing safe, sandbox-approved `.vskill` capabilities.
///
/// Network sockets, HTTP, and arbitrary filesystem access are intentionally absent
/// and denied fail-closed by the CapStudio host runtime.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityFlag {
    /// Read-only inspection of timeline clip/word metadata.
    TimelineReadOnly = 1 << 0,
    /// Structured numeric telemetry via `capstudio::log_metric`.
    MetricsLogging = 1 << 1,
    /// Pure-function kinetic caption style transformation.
    CaptionStyleTransform = 1 << 2,
    /// Pure-function audio DSP parameter calculation.
    AudioDspPure = 1 << 3,
}

/// Bitmask union of all recognized safe capability flags.
pub const ALL_SAFE_CAPABILITIES_MASK: u32 = (CapabilityFlag::TimelineReadOnly as u32)
    | (CapabilityFlag::MetricsLogging as u32)
    | (CapabilityFlag::CaptionStyleTransform as u32)
    | (CapabilityFlag::AudioDspPure as u32);

/// Signed 32-bit status codes returned across the `.vskill` WASM ABI boundary.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginStatus {
    /// Execution succeeded.
    Ok = 0,
    /// Caller supplied out-of-range or malformed arguments.
    InvalidInput = -1,
    /// Plugin requested an unrecognized or forbidden capability bit.
    CapabilityDenied = -2,
    /// Requested memory or fuel exceeded host sandbox limits.
    BudgetExceeded = -3,
    /// Guest ABI version did not match [`ABI_VERSION`].
    AbiMismatch = -4,
}

/// Static plugin metadata descriptor exported by `.vskill` guests.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VskillDescriptor {
    /// Guest ABI version (must equal [`ABI_VERSION`]).
    pub abi_version: u32,
    /// Bitmask of [`CapabilityFlag`] values requested by this plugin.
    pub capability_mask: u32,
    /// Requested linear memory ceiling in KiB (`1..=65_536`).
    pub max_memory_kib: u32,
    /// Suggested deterministic fuel budget (`1..=DEFAULT_FUEL_BUDGET`).
    pub suggested_fuel_budget: u64,
    /// Human-readable plugin identifier.
    pub name: &'static str,
    /// Semantic version string.
    pub version: &'static str,
}

impl VskillDescriptor {
    /// Validates descriptor invariants fail-closed at compile time or runtime.
    pub const fn validate(&self) -> Result<(), PluginStatus> {
        if self.abi_version != ABI_VERSION {
            return Err(PluginStatus::AbiMismatch);
        }
        if (self.capability_mask & !ALL_SAFE_CAPABILITIES_MASK) != 0 {
            return Err(PluginStatus::CapabilityDenied);
        }
        if self.max_memory_kib == 0 || self.max_memory_kib > MAX_LINEAR_MEMORY_KIB {
            return Err(PluginStatus::BudgetExceeded);
        }
        if self.suggested_fuel_budget == 0 || self.suggested_fuel_budget > DEFAULT_FUEL_BUDGET {
            return Err(PluginStatus::BudgetExceeded);
        }
        if self.name.is_empty() || self.version.is_empty() {
            return Err(PluginStatus::InvalidInput);
        }
        Ok(())
    }

    /// Returns `true` if the descriptor declares the given [`CapabilityFlag`].
    pub const fn has_capability(&self, flag: CapabilityFlag) -> bool {
        (self.capability_mask & (flag as u32)) != 0
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "capstudio")]
unsafe extern "C" {
    fn log_metric(metric_id: i32, value: i64);
}

#[cfg(not(target_arch = "wasm32"))]
mod native_mock {
    use core::sync::atomic::{AtomicI64, AtomicU32, AtomicUsize, Ordering};

    static LAST_METRIC_ID: AtomicU32 = AtomicU32::new(0);
    static LAST_METRIC_VALUE: AtomicI64 = AtomicI64::new(0);
    static METRIC_CALL_COUNT: AtomicUsize = AtomicUsize::new(0);

    pub fn record(metric_id: u32, value: i64) {
        LAST_METRIC_ID.store(metric_id, Ordering::SeqCst);
        LAST_METRIC_VALUE.store(value, Ordering::SeqCst);
        METRIC_CALL_COUNT.fetch_add(1, Ordering::SeqCst);
    }

    pub fn snapshot() -> (usize, u32, i64) {
        (
            METRIC_CALL_COUNT.load(Ordering::SeqCst),
            LAST_METRIC_ID.load(Ordering::SeqCst),
            LAST_METRIC_VALUE.load(Ordering::SeqCst),
        )
    }

    pub fn reset() {
        LAST_METRIC_ID.store(0, Ordering::SeqCst);
        LAST_METRIC_VALUE.store(0, Ordering::SeqCst);
        METRIC_CALL_COUNT.store(0, Ordering::SeqCst);
    }
}

/// Emits a structured numeric telemetry metric to the CapStudio host runtime
/// (`capstudio::log_metric`). On native test targets, records to an atomic harness.
pub fn emit_metric(metric_id: u32, value: i64) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: `capstudio::log_metric` is a pure host import with signature `(i32, i64) -> ()`.
    unsafe {
        log_metric(metric_id.cast_signed(), value);
    }
    #[cfg(not(target_arch = "wasm32"))]
    native_mock::record(metric_id, value);
}

/// Returns `(call_count, last_metric_id, last_metric_value)` on non-WASM test targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_metric_snapshot() -> (usize, u32, i64) {
    native_mock::snapshot()
}

/// Resets the native test metric harness on non-WASM test targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn reset_native_metrics() {
    native_mock::reset();
}

/// Reference `#![no_std]` `.vskill` kernel demonstrating safe input validation,
/// deterministic calculation, and host metric emission for kinetic caption emphasis.
///
/// Returns the number of emphasized words (`>= 0`) or a negative [`PluginStatus`] code.
pub fn run_caption_emphasis_kernel(word_count: i32, intensity_pct: i32) -> i32 {
    if word_count <= 0 || word_count > 10_000 || !(0..=100).contains(&intensity_pct) {
        return PluginStatus::InvalidInput as i32;
    }
    let emphasized = ((word_count as i64 * intensity_pct as i64) + 50) / 100;
    let clamped = if emphasized < 1 && intensity_pct > 0 {
        1
    } else {
        emphasized
    };
    emit_metric(METRIC_WORDS_STYLED, clamped);
    clamped as i32
}
