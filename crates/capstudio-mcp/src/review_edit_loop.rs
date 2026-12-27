// SPDX-License-Identifier: Apache-2.0

//! MCP `2026-07-28` agentic review-to-patch loop (`M38.1`).
//!
//! Implements `review.list_unresolved`, `review.propose_patch` (RFC 6902
//! dry-run diff preview without live mutation), and
//! `review.resolve_with_receipt` (atomic patch apply + deterministic receipt).

use json_patch::Patch;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::dry_run::plan_dry_run_patch;
use crate::error::{McpError, McpResult};

/// Maximum number of review items tracked per MCP review session.
pub const MAX_LOOP_REVIEW_ITEMS: usize = 2_048;

/// Single frame-accurate review item managed by the MCP review-edit loop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewLoopItem {
    /// Stable review thread identifier.
    pub id: String,
    /// Reviewer handle.
    pub author: String,
    /// Review feedback text.
    pub comment: String,
    /// Frame index on the timeline.
    pub frame_index: i64,
    /// Timeline frame rate.
    pub fps: f64,
    /// Whether this item has been resolved.
    pub resolved: bool,
    /// Deterministic resolution receipt once resolved.
    pub patch_receipt: Option<String>,
}

/// Non-mutating RFC 6902 dry-run patch proposal (`review.propose_patch`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewPatchProposal {
    /// Deterministic proposal identifier.
    pub proposal_id: String,
    /// Target review item identifier.
    pub review_id: String,
    /// Number of RFC 6902 patch operations in the proposal.
    pub operation_count: usize,
    /// Deduplicated JSON paths touched by the dry-run preview.
    pub changed_paths: Vec<String>,
    /// Preview of the patched timeline state (live state remains untouched).
    pub preview_state: Value,
}

/// Atomic resolution receipt returned by `review.resolve_with_receipt`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewResolutionReceipt {
    /// Deterministic receipt hash/identifier.
    pub receipt_id: String,
    /// Resolved review item identifier.
    pub review_id: String,
    /// Verifier note recorded alongside the receipt.
    pub verifier_note: String,
    /// Number of applied RFC 6902 operations.
    pub applied_ops: usize,
}

/// Stateful MCP `2026-07-28` review-edit loop coordinator.
#[derive(Debug, Clone)]
pub struct ReviewEditLoop {
    live_timeline: Value,
    items: Vec<ReviewLoopItem>,
}

impl ReviewEditLoop {
    /// Initializes a review-edit loop over a live timeline JSON document.
    pub fn new(live_timeline: Value, items: Vec<ReviewLoopItem>) -> McpResult<Self> {
        if items.len() > MAX_LOOP_REVIEW_ITEMS {
            return Err(McpError::InvalidArgument(format!(
                "review item count exceeds limit {MAX_LOOP_REVIEW_ITEMS}"
            )));
        }
        for item in &items {
            if item.id.trim().is_empty() || item.comment.trim().is_empty() {
                return Err(McpError::InvalidArgument(
                    "review item id and comment must be non-empty".into(),
                ));
            }
            if item.frame_index < 0 || !item.fps.is_finite() || item.fps <= 0.0 {
                return Err(McpError::InvalidArgument(
                    "review item frame_index must be >= 0 and fps must be finite > 0".into(),
                ));
            }
        }
        Ok(Self {
            live_timeline,
            items,
        })
    }

    /// Returns a read-only reference to the live timeline document.
    #[must_use]
    pub fn live_timeline(&self) -> &Value {
        &self.live_timeline
    }

    /// Implements `review.list_unresolved`: returns unresolved items sorted by `(frame_index, id)`.
    #[must_use]
    pub fn list_unresolved(&self) -> Vec<ReviewLoopItem> {
        let mut unresolved: Vec<ReviewLoopItem> = self
            .items
            .iter()
            .filter(|item| !item.resolved)
            .cloned()
            .collect();
        unresolved.sort_by(|a, b| {
            a.frame_index
                .cmp(&b.frame_index)
                .then_with(|| a.id.cmp(&b.id))
        });
        unresolved
    }

    /// Implements `review.propose_patch`: runs a non-mutating RFC 6902 dry-run preview.
    pub fn propose_patch(&self, review_id: &str, patch: &Patch) -> McpResult<ReviewPatchProposal> {
        let item = self.find_open_item(review_id)?;
        let preview = plan_dry_run_patch(&self.live_timeline, patch)?;
        let proposal_id = deterministic_receipt_tag(
            "prop",
            &item.id,
            item.frame_index,
            &preview.after,
            patch.0.len(),
        );
        Ok(ReviewPatchProposal {
            proposal_id,
            review_id: item.id.clone(),
            operation_count: patch.0.len(),
            changed_paths: preview.touched_paths,
            preview_state: preview.after,
        })
    }

    /// Implements `review.resolve_with_receipt`: validates via dry-run, commits atomically,
    /// marks the review item resolved, and emits a deterministic receipt.
    pub fn resolve_with_receipt(
        &mut self,
        review_id: &str,
        patch: &Patch,
        verifier_note: &str,
    ) -> McpResult<ReviewResolutionReceipt> {
        let note = verifier_note.trim();
        if note.is_empty() {
            return Err(McpError::InvalidArgument(
                "verifier_note cannot be empty".into(),
            ));
        }
        let proposal = self.propose_patch(review_id, patch)?;
        let idx = self
            .items
            .iter()
            .position(|item| item.id == review_id)
            .ok_or_else(|| McpError::InvalidArgument(format!("unknown review_id `{review_id}`")))?;

        let frame_index = self.items[idx].frame_index;
        let receipt_id = deterministic_receipt_tag(
            "rcpt",
            review_id,
            frame_index,
            &proposal.preview_state,
            proposal.operation_count,
        );

        self.live_timeline = proposal.preview_state;
        self.items[idx].resolved = true;
        self.items[idx].patch_receipt = Some(receipt_id.clone());

        Ok(ReviewResolutionReceipt {
            receipt_id,
            review_id: review_id.to_string(),
            verifier_note: note.to_string(),
            applied_ops: proposal.operation_count,
        })
    }

    fn find_open_item(&self, review_id: &str) -> McpResult<&ReviewLoopItem> {
        let item = self
            .items
            .iter()
            .find(|item| item.id == review_id)
            .ok_or_else(|| McpError::InvalidArgument(format!("unknown review_id `{review_id}`")))?;
        if item.resolved {
            return Err(McpError::InvalidArgument(format!(
                "review_id `{review_id}` is already resolved"
            )));
        }
        Ok(item)
    }
}

fn deterministic_receipt_tag(
    prefix: &str,
    review_id: &str,
    frame_index: i64,
    state: &Value,
    op_count: usize,
) -> String {
    let serialized = serde_json::to_string(state).unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in review_id
        .as_bytes()
        .iter()
        .chain(serialized.as_bytes().iter())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash ^= (frame_index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    hash ^= op_count as u64;
    format!("{prefix}_{frame_index}_{hash:016x}")
}
