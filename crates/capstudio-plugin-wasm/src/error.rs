// SPDX-License-Identifier: Apache-2.0

//! Error types for the CapStudio sandboxed WebAssembly `.vskill` plugin runtime.

use thiserror::Error;

/// Result alias for `capstudio-plugin-wasm` operations.
pub type PluginWasmResult<T> = Result<T, PluginWasmError>;

/// Unified error type returned by `.vskill` manifest validation, SHA-256 verification,
/// capability auditing, sandboxed instantiation, and deterministic execution.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PluginWasmError {
    /// The plugin manifest failed schema or field validation.
    #[error("invalid .vskill manifest: {0}")]
    InvalidManifest(String),

    /// The sandbox configuration contains invalid limits.
    #[error("invalid sandbox configuration: {0}")]
    InvalidConfig(String),

    /// The manifest `wasm_sha256` field is not a valid 64-character hex SHA-256 digest.
    #[error("invalid SHA-256 hex digest in manifest: {value}")]
    InvalidSha256Hex {
        /// The malformed digest string from the manifest.
        value: String,
    },

    /// The `.wasm` payload digest does not match the manifest `wasm_sha256` digest.
    #[error("wasm payload SHA-256 mismatch: expected {expected}, got {actual}")]
    Sha256Mismatch {
        /// Expected lowercase hex SHA-256 from the manifest.
        expected: String,
        /// Actual lowercase hex SHA-256 computed over the `.wasm` bytes.
        actual: String,
    },

    /// The manifest requested a capability that is permanently denied by the sandbox.
    #[error("capability '{capability}' denied: {reason}")]
    CapabilityDenied {
        /// Name of the requested capability.
        capability: String,
        /// Explanation of why the capability is denied.
        reason: String,
    },

    /// The `.wasm` module declares an import not present in the deny-by-default host ABI.
    #[error("unauthorized wasm import '{module}::{name}' rejected by sandbox")]
    UnauthorizedImport {
        /// Import module namespace requested by the guest.
        module: String,
        /// Import symbol name requested by the guest.
        name: String,
    },

    /// The `.wasm` binary failed validation or compilation.
    #[error("failed to compile wasm module: {0}")]
    CompileError(String),

    /// Instantiating the `.wasm` module failed.
    #[error("failed to instantiate wasm module: {0}")]
    InstantiationError(String),

    /// The requested exported function was not found on the module instance.
    #[error("exported function '{name}' not found in wasm module")]
    ExportNotFound {
        /// Name of the missing export.
        name: String,
    },

    /// The exported function has a signature incompatible with the host invocation.
    #[error("exported function '{name}' has incompatible signature: {details}")]
    IncompatibleExportSignature {
        /// Name of the exported function.
        name: String,
        /// Description of the expected vs. actual signature.
        details: String,
    },

    /// The plugin exhausted its deterministic execution fuel budget.
    #[error("wasm plugin ran out of fuel (budget: {budget}, consumed: {consumed})")]
    OutOfFuel {
        /// Total fuel allocated to the execution.
        budget: u64,
        /// Fuel consumed before trapping.
        consumed: u64,
    },

    /// The plugin attempted to allocate or grow linear memory beyond the sandbox cap.
    #[error(
        "wasm linear memory limit exceeded (requested: {requested_bytes} bytes, limit: {limit_bytes} bytes)"
    )]
    MemoryLimitExceeded {
        /// Requested memory size in bytes.
        requested_bytes: usize,
        /// Configured hard maximum memory size in bytes.
        limit_bytes: usize,
    },

    /// The plugin attempted to grow a WebAssembly table beyond the sandbox element cap.
    #[error(
        "wasm table element limit exceeded (requested: {requested_elements}, limit: {limit_elements})"
    )]
    TableLimitExceeded {
        /// Requested number of table elements.
        requested_elements: usize,
        /// Configured hard maximum number of table elements.
        limit_elements: usize,
    },

    /// The plugin trapped during execution (e.g., unreachable, integer divide-by-zero, OOB access).
    #[error("wasm plugin trapped during execution: {trap_code}")]
    ExecutionTrap {
        /// Formatted WebAssembly trap code.
        trap_code: String,
    },

    /// Catch-all runtime error from the underlying WebAssembly interpreter.
    #[error("wasm runtime error: {0}")]
    RuntimeError(String),
}
