// SPDX-License-Identifier: Apache-2.0

//! Non-destructive RFC 6902 `json-patch` dry-run diff preview planner for AI timeline edits.

use json_patch::{Patch, PatchOperation};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{McpError, McpResult};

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

/// Simulates applying an RFC 6902 [`Patch`] to `current_state` without mutating the live document.
///
/// Fails closed with [`McpError::DryRunPatchFailed`] if any operation (including `test` guards
/// or target paths) fails validation.
pub fn plan_dry_run_patch(current_state: &Value, patch: &Patch) -> McpResult<DryRunPreview> {
    if patch.0.is_empty() {
        return Err(McpError::InvalidArgument(
            "dry-run patch must contain at least one RFC 6902 operation".to_string(),
        ));
    }

    let mut simulated = current_state.clone();
    json_patch::patch(&mut simulated, &patch.0)
        .map_err(|err| McpError::DryRunPatchFailed(err.to_string()))?;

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
    let patch: Patch = serde_json::from_str(patch_json)
        .map_err(|err| McpError::DryRunPatchFailed(format!("invalid RFC 6902 patch JSON: {err}")))?;
    plan_dry_run_patch(current_state, &patch)
}
