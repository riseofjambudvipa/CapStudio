// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Pure Typed Software API Contracts
// Module:      crates/capstudio-api/src/lib.rs
// Purpose:     Root entry point for CapStudio core contracts: exact rational
//              timebase, timeline commands, CommandBus trait, AI provider
//              traits (OpenRouter/BYOK/Local), and secret redaction.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Zero UI, GPU, OS, SQLite, or network crate dependencies.
// Inputs:      Serializable domain requests and typed commands.
// Outputs:     Deterministic command results and typed error values.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]
#![deny(missing_docs)]

//! Pure typed contracts shared across every CapStudio crate, CLI, MCP server,
//! and Flutter bridge.

/// Provider-agnostic LLM and local secret redaction contracts.
pub mod ai;
/// Typed timeline domain models, commands, and `CommandBus` trait.
pub mod command;
/// Structured error taxonomy across CapStudio subsystems.
pub mod error;
/// Exact drift-free rational timebase (`RationalTime`).
pub mod time;

pub use ai::{
    ChatMessage, ChatRole, LlmProvider, LlmRequest, LlmResponse, ProviderCapabilities,
    SecretRedactor,
};
pub use command::{Clip, CommandBus, CommandReceipt, TimelineCommand, Track, TrackKind};
pub use error::{ApiError, ApiResult};
pub use time::RationalTime;

/// Current wire schema version for CapStudio project and command payloads.
pub const API_SCHEMA_VERSION: u32 = 1;
