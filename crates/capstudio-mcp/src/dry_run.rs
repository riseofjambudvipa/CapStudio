// SPDX-License-Identifier: Apache-2.0

//! Non-destructive RFC 6902 `json-patch` dry-run diff preview planner for AI timeline edits.

use json_patch::{Patch, PatchOperation};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{McpError, McpResult};

/// Maximum RFC 6902 operations permitted in a single dry-run patch.
pub const MAX_DRY_RUN_PATCH_OPS: usize = 64;

/// Maximum serialized byte size of the simulated state after each patch operation (2 MiB).
pub const MAX_DRY_RUN_SIMULATED_BYTES: usize = 2 * 1024 * 1024;

/// Reviewable dry-run preview produced before any AI tool mutates live project state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DryRunPreview {
    /// Original immutable state snapshot prior to patch application.
    pub before: Value,
    /// Simulated post-patch state snapshot.
    pub after: Value,
    /// RFC 6902 operations that were validated and applied.
    pub operations: Vec<PatchOperation>,
    /// Deduplicated, sorted JSON Pointer paths touched by the patch.
    pub touched_paths: Vec<String>,
    /// True if `after != before`.
    pub has_changes: bool,
}

fn check_state_size(value: &Value) -> McpResult<()> {
    let bytes = serde_json::to_vec(value)
        .map_err(|err| McpError::DryRunPatchFailed(format!("state serialization failed: {err}")))?;
    if bytes.len() > MAX_DRY_RUN_SIMULATED_BYTES {
        return Err(McpError::DryRunPatchFailed(format!(
            "simulated state size ({} bytes) exceeds {} byte safety cap",
            bytes.len(),
            MAX_DRY_RUN_SIMULATED_BYTES
        )));
    }
    Ok(())
}

/// Simulates applying an RFC 6902 [`Patch`] to `current_state` without mutating the live document.
///
/// Fails closed with [`McpError::InvalidArgument`] or [`McpError::DryRunPatchFailed`] if the
/// patch is empty, exceeds [`MAX_DRY_RUN_PATCH_OPS`], amplifies state beyond
/// [`MAX_DRY_RUN_SIMULATED_BYTES`], or fails operation/test validation.
pub fn plan_dry_run_patch(current_state: &Value, patch: &Patch) -> McpResult<DryRunPreview> {
    if patch.0.is_empty() {
        return Err(McpError::InvalidArgument(
            "dry-run patch must contain at least one RFC 6902 operation".to_string(),
        ));
    }
    if patch.0.len() > MAX_DRY_RUN_PATCH_OPS {
        return Err(McpError::InvalidArgument(format!(
            "dry-run patch operation count ({}) exceeds maximum ({MAX_DRY_RUN_PATCH_OPS})",
            patch.0.len()
        )));
    }
    check_state_size(current_state)?;

    let mut simulated = current_state.clone();
    for op in &patch.0 {
        json_patch::patch(&mut simulated, std::slice::from_ref(op))
            .map_err(|err| McpError::DryRunPatchFailed(err.to_string()))?;
        check_state_size(&simulated)?;
    }

    let mut touched_paths: Vec<String> = patch
        .0
        .iter()
        .map(|op| op.path().as_str().to_string())
        .collect();
    touched_paths.sort();
    touched_paths.dedup();

    let has_changes = &simulated != current_state;
    Ok(DryRunPreview {
        before: current_state.clone(),
        after: simulated,
        operations: patch.0.clone(),
        touched_paths,
        has_changes,
    })
}

/// Parses a JSON-encoded RFC 6902 patch array and executes [`plan_dry_run_patch`].
pub fn plan_dry_run_patch_json(
    current_state: &Value,
    patch_json: &str,
) -> McpResult<DryRunPreview> {
    if patch_json.len() > MAX_DRY_RUN_SIMULATED_BYTES {
        return Err(McpError::InvalidArgument(format!(
            "patch JSON payload ({} bytes) exceeds {} byte limit",
            patch_json.len(),
            MAX_DRY_RUN_SIMULATED_BYTES
        )));
    }
    let patch: Patch = serde_json::from_str(patch_json)
        .map_err(|err| McpError::DryRunPatchFailed(format!("invalid RFC 6902 patch JSON: {err}")))?;
    plan_dry_run_patch(current_state, &patch)
}
