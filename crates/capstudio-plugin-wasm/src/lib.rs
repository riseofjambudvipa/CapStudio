// SPDX-License-Identifier: Apache-2.0

//! Zero-GPL, 6-platform (including iOS no-JIT and `wasm32`) sandboxed `.vskill`
//! WebAssembly plugin runtime for CapStudio.
//!
//! Uses `wasmi` (pure-Rust interpreter, zero JIT compilation) with:
//! - Fail-closed SHA-256 verification of `.wasm` payloads before compilation.
//! - Deny-by-default import auditing (zero network, zero WASI, zero filesystem).
//! - Deterministic fuel metering to terminate infinite loops cleanly.
//! - Hard linear-memory and table element caps enforced via `ResourceLimiter`.

pub mod error;
pub mod manifest;
pub mod sandbox;
pub mod wit_abi;

use serde::{Deserialize, Serialize};
use wasmi::{Caller, Config, Engine, Linker, Module, Store, TrapCode, Val};

pub use crate::error::{PluginWasmError, PluginWasmResult};
pub use crate::manifest::{VskillCapabilities, VskillManifest, compute_wasm_sha256_hex};
pub use crate::sandbox::{
    DEFAULT_FUEL_BUDGET, DEFAULT_MAX_MEMORY_BYTES, DEFAULT_MAX_METRIC_LOGS,
    DEFAULT_MAX_TABLE_ELEMENTS, HOST_FN_LOG_METRIC, HOST_MODULE_CAPSTUDIO, MetricRecord,
    WasmSandboxConfig,
};
pub use crate::wit_abi::{
    WitAbiVersion, WitCapabilityAudit, audit_zero_ambient_authority, negotiate_wit_abi,
    validate_checked_pcm_buffer, validate_checked_rgba_buffer,
};

use crate::sandbox::SandboxHostState;

/// Execution telemetry and return value produced by a completed `.vskill` plugin run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginExecutionReport {
    /// Plugin identifier from the verified [`VskillManifest`].
    pub plugin_id: String,
    /// Name of the exported WebAssembly function that was executed.
    pub export_name: String,
    /// Signed 32-bit integer return value produced by the plugin export.
    pub return_value: i32,
    /// Total fuel allocated to the execution store.
    pub fuel_budget: u64,
    /// Deterministic fuel units consumed during instantiation and execution.
    pub fuel_consumed: u64,
    /// Remaining fuel units after execution completed.
    pub fuel_remaining: u64,
    /// Telemetry metrics recorded via `capstudio::log_metric`.
    pub metrics: Vec<MetricRecord>,
    /// Number of metrics dropped after hitting `max_metric_logs`.
    pub dropped_metrics: usize,
}

/// Pure-Rust, zero-JIT WebAssembly runtime for executing sandboxed `.vskill` plugins.
#[derive(Debug, Clone)]
pub struct WasmPluginRuntime {
    config: WasmSandboxConfig,
    engine: Engine,
}

impl WasmPluginRuntime {
    /// Constructs a new [`WasmPluginRuntime`] with the given [`WasmSandboxConfig`].
    pub fn new(config: WasmSandboxConfig) -> Result<Self, PluginWasmError> {
        config.validate()?;

        let mut engine_config = Config::default();
        engine_config.consume_fuel(true).wasm_multi_memory(false);

        let engine = Engine::new(&engine_config);
        Ok(Self { config, engine })
    }

    /// Constructs a new [`WasmPluginRuntime`] using [`WasmSandboxConfig::default`].
    pub fn with_default_config() -> Result<Self, PluginWasmError> {
        Self::new(WasmSandboxConfig::default())
    }

    /// Returns the active sandbox configuration.
    #[must_use]
    pub fn config(&self) -> &WasmSandboxConfig {
        &self.config
    }

    /// Verifies, compiles, instantiates, and invokes the manifest's default `entry_export`
    /// with zero arguments and an `i32` return value.
    pub fn execute_entry(
        &self,
        manifest: &VskillManifest,
        wasm_bytes: &[u8],
    ) -> Result<PluginExecutionReport, PluginWasmError> {
        self.execute_export_i32(manifest, wasm_bytes, &manifest.entry_export, &[])
    }

    /// Verifies, compiles, instantiates, and invokes an exported function taking `args` (`i32`)
    /// and returning a single `i32`, returning deterministic fuel and telemetry data.
    pub fn execute_export_i32(
        &self,
        manifest: &VskillManifest,
        wasm_bytes: &[u8],
        export_name: &str,
        args: &[i32],
    ) -> Result<PluginExecutionReport, PluginWasmError> {
        const MAX_WASM_MODULE_BYTES: usize = 16 * 1024 * 1024;
        if wasm_bytes.len() > MAX_WASM_MODULE_BYTES {
            return Err(PluginWasmError::CompileError(format!(
                "wasm module size {} exceeds {MAX_WASM_MODULE_BYTES} byte sandbox cap",
                wasm_bytes.len()
            )));
        }
        // 1. Fail-closed manifest & SHA-256 verification BEFORE touching the Wasm parser.
        manifest.validate()?;
        manifest.verify_wasm_sha256(wasm_bytes)?;

        // 2. Compile & validate WebAssembly binary with the pure-Rust interpreter.
        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|err| PluginWasmError::CompileError(err.to_string()))?;

        // 3. Deny-by-default import audit BEFORE instantiation.
        audit_module_imports(&module, manifest)?;

        // 4. Create isolated Store with ResourceLimiter and deterministic fuel budget.
        let mut store = Store::new(&self.engine, SandboxHostState::new(&self.config));
        store.limiter(|state| &mut state.limiter);
        store
            .set_fuel(self.config.fuel_budget)
            .map_err(|err| PluginWasmError::RuntimeError(err.to_string()))?;

        // 5. Register ONLY the minimal CapStudio host ABI (zero sockets/HTTP/FS/WASI).
        let mut linker: Linker<SandboxHostState> = Linker::new(&self.engine);
        if manifest.capabilities.allow_metrics_logging {
            linker
                .func_wrap(
                    HOST_MODULE_CAPSTUDIO,
                    HOST_FN_LOG_METRIC,
                    |mut caller: Caller<'_, SandboxHostState>, metric_id: i32, value: i64| {
                        caller
                            .data_mut()
                            .record_metric(metric_id.cast_unsigned(), value);
                    },
                )
                .map_err(|err| PluginWasmError::InstantiationError(err.to_string()))?;
        }

        // 6. Instantiate and run optional start function under fuel + memory limits.
        let instance = linker
            .instantiate_and_start(&mut store, &module)
            .map_err(|err| self.classify_error(&store, err, true))?;

        // 7. Resolve target export and validate signature before invocation.
        let func = instance
            .get_func(&store, export_name)
            .ok_or_else(|| PluginWasmError::ExportNotFound {
                name: export_name.to_string(),
            })?;

        let func_ty = func.ty(&store);
        if func_ty.params().len() != args.len()
            || !func_ty
                .params()
                .iter()
                .all(|ty| matches!(ty, wasmi::ValType::I32))
            || func_ty.results() != [wasmi::ValType::I32]
        {
            return Err(PluginWasmError::IncompatibleExportSignature {
                name: export_name.to_string(),
                details: format!(
                    "expected {} i32 param(s) -> i32, found {:?} -> {:?}",
                    args.len(),
                    func_ty.params(),
                    func_ty.results()
                ),
            });
        }

        let wasm_args: Vec<Val> = args.iter().copied().map(Val::I32).collect();
        let mut results = [Val::I32(0)];

        func.call(&mut store, &wasm_args, &mut results)
            .map_err(|err| self.classify_error(&store, err, false))?;

        let return_value = match &results[0] {
            Val::I32(val) => *val,
            other => {
                return Err(PluginWasmError::IncompatibleExportSignature {
                    name: export_name.to_string(),
                    details: format!("expected i32 result, got {other:?}"),
                });
            }
        };

        let fuel_remaining = store
            .get_fuel()
            .map_err(|err| PluginWasmError::RuntimeError(err.to_string()))?;
        let fuel_consumed = self.config.fuel_budget.saturating_sub(fuel_remaining);

        let host_state = store.into_data();
        Ok(PluginExecutionReport {
            plugin_id: manifest.id.clone(),
            export_name: export_name.to_string(),
            return_value,
            fuel_budget: self.config.fuel_budget,
            fuel_consumed,
            fuel_remaining,
            metrics: host_state.metrics,
            dropped_metrics: host_state.dropped_metrics,
        })
    }

    fn classify_error(
        &self,
        store: &Store<SandboxHostState>,
        err: wasmi::Error,
        during_instantiation: bool,
    ) -> PluginWasmError {
        let limiter = &store.data().limiter;
        if let Some(violation) = limiter.memory_violation {
            return PluginWasmError::MemoryLimitExceeded {
                requested_bytes: violation.requested,
                limit_bytes: violation.limit,
            };
        }
        if let Some(violation) = limiter.table_violation {
            return PluginWasmError::TableLimitExceeded {
                requested_elements: violation.requested,
                limit_elements: violation.limit,
            };
        }

        if let Some(trap_code) = err.as_trap_code() {
            if trap_code == TrapCode::OutOfFuel {
                let remaining = store.get_fuel().unwrap_or(0);
                let consumed = self.config.fuel_budget.saturating_sub(remaining);
                return PluginWasmError::OutOfFuel {
                    budget: self.config.fuel_budget,
                    consumed,
                };
            }
            return PluginWasmError::ExecutionTrap {
                trap_code: format!("{trap_code:?}"),
            };
        }

        if during_instantiation {
            PluginWasmError::InstantiationError(err.to_string())
        } else {
            PluginWasmError::RuntimeError(err.to_string())
        }
    }
}

fn audit_module_imports(
    module: &Module,
    manifest: &VskillManifest,
) -> Result<(), PluginWasmError> {
    for import in module.imports() {
        let module_name = import.module();
        let symbol_name = import.name();
        let allowed = manifest.capabilities.allow_metrics_logging
            && module_name == HOST_MODULE_CAPSTUDIO
            && symbol_name == HOST_FN_LOG_METRIC;

        if !allowed {
            return Err(PluginWasmError::UnauthorizedImport {
                module: module_name.to_string(),
                name: symbol_name.to_string(),
            });
        }
    }
    Ok(())
}
