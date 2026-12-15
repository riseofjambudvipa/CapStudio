// SPDX-License-Identifier: Apache-2.0

//! Sandbox resource limits, deterministic fuel defaults, and bounded host state.

use serde::{Deserialize, Serialize};
use wasmi::ResourceLimiter;
use wasmi::errors::{LimiterError, MemoryError, TableError};

use crate::error::PluginWasmError;

/// Default deterministic execution fuel budget per plugin invocation (10M units).
pub const DEFAULT_FUEL_BUDGET: u64 = 10_000_000;

/// Default hard linear-memory cap per plugin instance (64 MiB).
pub const DEFAULT_MAX_MEMORY_BYTES: usize = 64 * 1024 * 1024;

/// Default hard table element cap per plugin instance (10,000 elements).
pub const DEFAULT_MAX_TABLE_ELEMENTS: usize = 10_000;

/// Default maximum number of telemetry metrics buffered per invocation.
pub const DEFAULT_MAX_METRIC_LOGS: usize = 1_024;

/// Host module namespace exposed to `.vskill` plugins.
pub const HOST_MODULE_CAPSTUDIO: &str = "capstudio";

/// Host telemetry function name exposed under [`HOST_MODULE_CAPSTUDIO`].
pub const HOST_FN_LOG_METRIC: &str = "log_metric";

/// Resource and execution limits applied to every sandboxed `.vskill` plugin run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasmSandboxConfig {
    /// Deterministic instruction fuel budget granted to the plugin store.
    pub fuel_budget: u64,

    /// Hard upper bound on linear memory size in bytes (default: 64 MiB).
    pub max_memory_bytes: usize,

    /// Hard upper bound on WebAssembly table elements (default: 10,000).
    pub max_table_elements: usize,

    /// Maximum number of instances permitted in a store (default: 1).
    pub max_instances: usize,

    /// Maximum number of tables permitted in a store (default: 1).
    pub max_tables: usize,

    /// Maximum number of linear memories permitted in a store (default: 1).
    pub max_memories: usize,

    /// Maximum number of `capstudio::log_metric` entries retained in memory (default: 1,024).
    pub max_metric_logs: usize,

    /// If `true`, `memory.grow` / `table.grow` exceeding caps traps immediately instead of returning `-1`.
    pub trap_on_grow_failure: bool,
}

impl Default for WasmSandboxConfig {
    fn default() -> Self {
        Self {
            fuel_budget: DEFAULT_FUEL_BUDGET,
            max_memory_bytes: DEFAULT_MAX_MEMORY_BYTES,
            max_table_elements: DEFAULT_MAX_TABLE_ELEMENTS,
            max_instances: 1,
            max_tables: 1,
            max_memories: 1,
            max_metric_logs: DEFAULT_MAX_METRIC_LOGS,
            trap_on_grow_failure: true,
        }
    }
}

impl WasmSandboxConfig {
    /// Validates that all sandbox limits are non-zero and internally consistent.
    pub fn validate(&self) -> Result<(), PluginWasmError> {
        if self.fuel_budget == 0 {
            return Err(PluginWasmError::InvalidConfig(
                "fuel_budget must be greater than zero".to_string(),
            ));
        }
        if self.max_memory_bytes == 0 {
            return Err(PluginWasmError::InvalidConfig(
                "max_memory_bytes must be greater than zero".to_string(),
            ));
        }
        if self.max_instances == 0 {
            return Err(PluginWasmError::InvalidConfig(
                "max_instances must be greater than zero".to_string(),
            ));
        }
        if self.max_memories == 0 {
            return Err(PluginWasmError::InvalidConfig(
                "max_memories must be greater than zero".to_string(),
            ));
        }
        Ok(())
    }
}

/// A single telemetry metric emitted by a plugin via `capstudio::log_metric`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricRecord {
    /// Numeric metric identifier defined by the plugin.
    pub metric_id: u32,
    /// Signed 64-bit metric value.
    pub value: i64,
}

/// Recorded memory or table limit breach captured by [`SandboxResourceLimiter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LimitViolation {
    pub requested: usize,
    pub limit: usize,
}

/// Enforces hard linear-memory and table element caps for a `wasmi::Store`.
#[derive(Debug, Clone)]
pub(crate) struct SandboxResourceLimiter {
    max_memory_bytes: usize,
    max_table_elements: usize,
    max_instances: usize,
    max_tables: usize,
    max_memories: usize,
    trap_on_grow_failure: bool,
    pub(crate) memory_violation: Option<LimitViolation>,
    pub(crate) table_violation: Option<LimitViolation>,
}

impl SandboxResourceLimiter {
    pub(crate) fn from_config(config: &WasmSandboxConfig) -> Self {
        Self {
            max_memory_bytes: config.max_memory_bytes,
            max_table_elements: config.max_table_elements,
            max_instances: config.max_instances,
            max_tables: config.max_tables,
            max_memories: config.max_memories,
            trap_on_grow_failure: config.trap_on_grow_failure,
            memory_violation: None,
            table_violation: None,
        }
    }
}

impl ResourceLimiter for SandboxResourceLimiter {
    fn memory_growing(
        &mut self,
        _current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool, LimiterError> {
        if desired > self.max_memory_bytes {
            self.memory_violation = Some(LimitViolation {
                requested: desired,
                limit: self.max_memory_bytes,
            });
            if self.trap_on_grow_failure {
                return Err(LimiterError::ResourceLimiterDeniedAllocation);
            }
            return Ok(false);
        }
        if let Some(max) = maximum
            && desired > max
        {
            if self.trap_on_grow_failure {
                return Err(LimiterError::ResourceLimiterDeniedAllocation);
            }
            return Ok(false);
        }
        Ok(true)
    }

    fn memory_grow_failed(&mut self, _error: &MemoryError) -> Result<(), LimiterError> {
        if self.trap_on_grow_failure {
            return Err(LimiterError::ResourceLimiterDeniedAllocation);
        }
        Ok(())
    }

    fn table_growing(
        &mut self,
        _current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool, LimiterError> {
        if desired > self.max_table_elements {
            self.table_violation = Some(LimitViolation {
                requested: desired,
                limit: self.max_table_elements,
            });
            if self.trap_on_grow_failure {
                return Err(LimiterError::ResourceLimiterDeniedAllocation);
            }
            return Ok(false);
        }
        if let Some(max) = maximum
            && desired > max
        {
            if self.trap_on_grow_failure {
                return Err(LimiterError::ResourceLimiterDeniedAllocation);
            }
            return Ok(false);
        }
        Ok(true)
    }

    fn table_grow_failed(&mut self, _error: &TableError) -> Result<(), LimiterError> {
        if self.trap_on_grow_failure {
            return Err(LimiterError::ResourceLimiterDeniedAllocation);
        }
        Ok(())
    }

    fn instances(&self) -> usize {
        self.max_instances
    }

    fn tables(&self) -> usize {
        self.max_tables
    }

    fn memories(&self) -> usize {
        self.max_memories
    }
}

/// Host state stored inside each `wasmi::Store` for a single plugin invocation.
#[derive(Debug)]
pub(crate) struct SandboxHostState {
    pub(crate) limiter: SandboxResourceLimiter,
    pub(crate) metrics: Vec<MetricRecord>,
    max_metric_logs: usize,
    pub(crate) dropped_metrics: usize,
}

impl SandboxHostState {
    pub(crate) fn new(config: &WasmSandboxConfig) -> Self {
        Self {
            limiter: SandboxResourceLimiter::from_config(config),
            metrics: Vec::new(),
            max_metric_logs: config.max_metric_logs,
            dropped_metrics: 0,
        }
    }

    pub(crate) fn record_metric(&mut self, metric_id: u32, value: i64) {
        if self.metrics.len() < self.max_metric_logs {
            self.metrics.push(MetricRecord { metric_id, value });
        } else {
            self.dropped_metrics = self.dropped_metrics.saturating_add(1);
        }
    }
}
