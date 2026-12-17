// SPDX-License-Identifier: Apache-2.0

//! Stateless MCP `2026-07-28` capability discovery, deterministic `tools/list` ETag caching,
//! `subscriptions/listen` filter validation, `io.modelcontextprotocol/tasks` bounded async
//! task orchestration, and all-or-nothing atomic multi-tool RFC 6902 batch execution.

use std::collections::{BTreeMap, BTreeSet};

use json_patch::Patch;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{McpError, McpResult};
use crate::http_server::{McpToolDescriptor, capstudio_mcp_tools};
use crate::security::MCP_PROTOCOL_VERSION;

/// Official MCP `2026-07-28` async tasks extension identifier.
pub const MCP_TASKS_EXTENSION_ID: &str = "io.modelcontextprotocol/tasks";
/// Default `tools/list` cache TTL in milliseconds (5 minutes).
pub const DEFAULT_TOOLS_CACHE_TTL_MS: u64 = 300_000;
/// Default cache scope advertised by stateless `server/discover`.
pub const DEFAULT_TOOLS_CACHE_SCOPE: &str = "server";

const ALLOWED_SUBSCRIPTION_PREFIXES: &[&str] = &["timeline/", "tasks/", "tools/", "review/"];

/// Cache metadata for deterministic `tools/list` responses in MCP `2026-07-28`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsCachePolicy {
    /// Deterministic strong ETag derived from the canonical tool catalog.
    pub etag: String,
    /// Client cache time-to-live in milliseconds.
    pub ttl_ms: u64,
    /// Cache scope (`"server"` or `"client"`).
    pub cache_scope: String,
}

/// Stateless MCP `2026-07-28` `server/discover` capability card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerDiscoverResponse {
    /// Negotiated stateless MCP protocol version (`"2026-07-28"`).
    pub protocol_version: String,
    /// Human-readable server identifier.
    pub server_name: String,
    /// Server semantic version string.
    pub server_version: String,
    /// Always `true` under MCP `2026-07-28` stateless operation.
    pub stateless: bool,
    /// Cacheability metadata and deterministic ETag for `tools/list`.
    pub tools_cache: ToolsCachePolicy,
    /// Whether `subscriptions/listen` filter registration is enabled.
    pub subscriptions_supported: bool,
    /// Advertised MCP extension URIs (including `io.modelcontextprotocol/tasks`).
    pub extensions: Vec<String>,
}

/// Result of a conditional `tools/list` lookup honoring `If-None-Match`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedToolsListResponse {
    /// Current deterministic strong ETag of the tool catalog.
    pub etag: String,
    /// Cache TTL in milliseconds.
    pub ttl_ms: u64,
    /// Cache scope advertised for the catalog.
    pub cache_scope: String,
    /// `true` when `If-None-Match` matched `etag` (HTTP 304 Not Modified equivalent).
    pub not_modified: bool,
    /// Tool descriptors included on cache miss, or `None` on cache hit.
    pub tools: Option<Vec<McpToolDescriptor>>,
}

/// Client filter submitted to `subscriptions/listen`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionFilter {
    /// Topic URI prefix or exact topic (must start with an allowed namespace).
    pub topic: String,
    /// Non-empty list of event types to receive (e.g. `"changed"`, `"progress"`).
    pub event_types: Vec<String>,
    /// Whether event notifications should include full JSON payloads.
    pub include_payload: bool,
}

/// Active subscription entry stored by [`SubscriptionRegistry`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionRegistration {
    /// Deterministic server-assigned subscription identifier.
    pub subscription_id: String,
    /// Normalized subscribed topic.
    pub topic: String,
    /// Deduplicated, sorted event types subscribed to.
    pub event_types: Vec<String>,
    /// Whether notifications include full JSON payloads.
    pub include_payload: bool,
    /// Always `true` while registered.
    pub active: bool,
}

/// Bounded registry validating and tracking `subscriptions/listen` filters.
#[derive(Debug, Clone)]
pub struct SubscriptionRegistry {
    max_subscriptions: usize,
    next_seq: u64,
    entries: BTreeMap<String, SubscriptionRegistration>,
}

impl SubscriptionRegistry {
    /// Creates a bounded subscription registry rejecting zero capacity.
    pub fn new(max_subscriptions: usize) -> McpResult<Self> {
        if max_subscriptions == 0 {
            return Err(McpError::InvalidArgument("max_subscriptions must be > 0".into()));
        }
        Ok(Self { max_subscriptions, next_seq: 1, entries: BTreeMap::new() })
    }

    /// Validates and registers a `subscriptions/listen` filter.
    pub fn register(&mut self, filter: &SubscriptionFilter) -> McpResult<SubscriptionRegistration> {
        if self.entries.len() >= self.max_subscriptions {
            return Err(McpError::InvalidPayload(format!("subscription limit reached ({})", self.max_subscriptions)));
        }
        let topic = filter.topic.trim();
        if topic.is_empty() || topic.contains('*') || topic.contains("..") {
            return Err(McpError::InvalidArgument("invalid subscription topic".into()));
        }
        if !ALLOWED_SUBSCRIPTION_PREFIXES.iter().any(|p| topic.starts_with(p) && topic.len() > p.len()) {
            return Err(McpError::InvalidArgument(format!("disallowed subscription namespace `{topic}`")));
        }
        if filter.event_types.is_empty() {
            return Err(McpError::InvalidArgument("subscription requires at least one event type".into()));
        }
        let mut normalized_events = BTreeSet::new();
        for ev in &filter.event_types {
            let trimmed = ev.trim();
            if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')) {
                return Err(McpError::InvalidArgument(format!("invalid event type `{ev}`")));
            }
            normalized_events.insert(trimmed.to_string());
        }
        let subscription_id = format!("sub-{:06}", self.next_seq);
        self.next_seq += 1;
        let reg = SubscriptionRegistration {
            subscription_id: subscription_id.clone(),
            topic: topic.to_string(),
            event_types: normalized_events.into_iter().collect(),
            include_payload: filter.include_payload,
            active: true,
        };
        self.entries.insert(subscription_id, reg.clone());
        Ok(reg)
    }

    /// Removes an active subscription by ID, returning `true` if it existed.
    pub fn unsubscribe(&mut self, subscription_id: &str) -> bool {
        self.entries.remove(subscription_id).is_some()
    }

    /// Lists all active subscriptions in deterministic ID order.
    #[must_use]
    pub fn list(&self) -> Vec<SubscriptionRegistration> {
        self.entries.values().cloned().collect()
    }
}

/// Lifecycle state of an async job managed under `io.modelcontextprotocol/tasks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AsyncTaskState {
    /// Task accepted and waiting for execution capacity.
    Queued,
    /// Task is actively executing.
    Running,
    /// Task finished successfully with a result payload.
    Completed,
    /// Task terminated with an error.
    Failed,
    /// Task was cancelled before completion.
    Cancelled,
}

impl AsyncTaskState {
    /// Returns `true` if the task is in a terminal state (`Completed`, `Failed`, or `Cancelled`).
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// Snapshot of a tracked async MCP task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AsyncTaskRecord {
    /// Stable server-assigned task identifier.
    pub task_id: String,
    /// Target MCP tool name being executed.
    pub tool_name: String,
    /// Current lifecycle state.
    pub state: AsyncTaskState,
    /// Monotonic progress percentage (`0..=100`).
    pub progress_pct: u8,
    /// Input arguments snapshot captured at enqueue time.
    pub arguments: Value,
    /// Output payload populated when `state == AsyncTaskState::Completed`.
    pub result: Option<Value>,
    /// Error description populated when `state == AsyncTaskState::Failed`.
    pub error: Option<String>,
}

/// Bounded in-memory orchestrator for `io.modelcontextprotocol/tasks`.
#[derive(Debug, Clone)]
pub struct McpTaskOrchestrator {
    max_active_tasks: usize,
    next_seq: u64,
    tasks: BTreeMap<String, AsyncTaskRecord>,
}

impl McpTaskOrchestrator {
    /// Creates a bounded task orchestrator with a positive maximum active-task limit.
    pub fn new(max_active_tasks: usize) -> McpResult<Self> {
        if max_active_tasks == 0 {
            return Err(McpError::InvalidArgument("max_active_tasks must be > 0".into()));
        }
        Ok(Self { max_active_tasks, next_seq: 1, tasks: BTreeMap::new() })
    }

    /// Returns the number of currently active (`Queued` or `Running`) tasks.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.tasks.values().filter(|t| !t.state.is_terminal()).count()
    }

    /// Enqueues a new async task in [`AsyncTaskState::Queued`] state if capacity permits.
    pub fn enqueue_task(&mut self, tool_name: &str, arguments: Value) -> McpResult<AsyncTaskRecord> {
        let trimmed = tool_name.trim();
        if trimmed.is_empty() {
            return Err(McpError::InvalidArgument("tool_name must not be empty".into()));
        }
        if self.active_count() >= self.max_active_tasks {
            return Err(McpError::InvalidPayload(format!("task queue capacity reached ({})", self.max_active_tasks)));
        }
        let task_id = format!("task-{:06}", self.next_seq);
        self.next_seq += 1;
        let record = AsyncTaskRecord {
            task_id: task_id.clone(),
            tool_name: trimmed.to_string(),
            state: AsyncTaskState::Queued,
            progress_pct: 0,
            arguments,
            result: None,
            error: None,
        };
        self.tasks.insert(task_id, record.clone());
        Ok(record)
    }

    /// Transitions a [`AsyncTaskState::Queued`] task to [`AsyncTaskState::Running`].
    pub fn start_task(&mut self, task_id: &str) -> McpResult<AsyncTaskRecord> {
        let task = self.get_task_mut(task_id)?;
        require_state(task_id, task.state, AsyncTaskState::Queued, "start")?;
        task.state = AsyncTaskState::Running;
        Ok(task.clone())
    }

    /// Updates progress (`0..=100`) on a [`AsyncTaskState::Running`] task.
    pub fn update_progress(&mut self, task_id: &str, progress_pct: u8) -> McpResult<AsyncTaskRecord> {
        if progress_pct > 100 {
            return Err(McpError::InvalidArgument("progress_pct must be within 0..=100".into()));
        }
        let task = self.get_task_mut(task_id)?;
        require_state(task_id, task.state, AsyncTaskState::Running, "update progress for")?;
        task.progress_pct = progress_pct;
        Ok(task.clone())
    }

    /// Transitions a [`AsyncTaskState::Running`] task to [`AsyncTaskState::Completed`].
    pub fn complete_task(&mut self, task_id: &str, result: Value) -> McpResult<AsyncTaskRecord> {
        let task = self.get_task_mut(task_id)?;
        require_state(task_id, task.state, AsyncTaskState::Running, "complete")?;
        task.state = AsyncTaskState::Completed;
        task.progress_pct = 100;
        task.result = Some(result);
        task.error = None;
        Ok(task.clone())
    }

    /// Transitions a non-terminal task to [`AsyncTaskState::Failed`].
    pub fn fail_task(&mut self, task_id: &str, reason: &str) -> McpResult<AsyncTaskRecord> {
        let trimmed = reason.trim();
        if trimmed.is_empty() {
            return Err(McpError::InvalidArgument("failure reason must not be empty".into()));
        }
        let task = self.get_task_mut(task_id)?;
        require_non_terminal(task_id, task.state, "fail")?;
        task.state = AsyncTaskState::Failed;
        task.error = Some(trimmed.to_string());
        Ok(task.clone())
    }

    /// Cancels a [`AsyncTaskState::Queued`] or [`AsyncTaskState::Running`] task.
    pub fn cancel_task(&mut self, task_id: &str) -> McpResult<AsyncTaskRecord> {
        let task = self.get_task_mut(task_id)?;
        require_non_terminal(task_id, task.state, "cancel")?;
        task.state = AsyncTaskState::Cancelled;
        Ok(task.clone())
    }

    /// Fetches a task record by ID.
    #[must_use]
    pub fn get_task(&self, task_id: &str) -> Option<&AsyncTaskRecord> {
        self.tasks.get(task_id)
    }

    /// Lists all tracked tasks in deterministic task-ID order.
    #[must_use]
    pub fn list_tasks(&self) -> Vec<&AsyncTaskRecord> {
        self.tasks.values().collect()
    }

    fn get_task_mut(&mut self, task_id: &str) -> McpResult<&mut AsyncTaskRecord> {
        self.tasks
            .get_mut(task_id)
            .ok_or_else(|| McpError::InvalidArgument(format!("unknown async task `{task_id}`")))
    }
}

/// Single step in an atomic multi-tool RFC 6902 timeline batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtomicToolBatchStep {
    /// MCP tool name responsible for this patch step.
    pub tool_name: String,
    /// RFC 6902 JSON Patch operations to apply in sequence.
    pub patch: Patch,
}

/// Summary returned when [`execute_atomic_tool_batch`] commits all steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtomicBatchReport {
    /// Total number of batch steps committed.
    pub applied_steps: usize,
    /// Deduplicated, sorted JSON Pointer paths mutated across all steps.
    pub touched_paths: Vec<String>,
    /// Deterministic state ETag computed from the committed post-batch snapshot.
    pub state_etag: String,
}

/// Computes a deterministic strong ETag (`"mcp-tools-<32-hex>"`) over a slice of tools.
#[must_use]
pub fn compute_tools_etag(tools: &[McpToolDescriptor]) -> String {
    let mut sorted = tools.to_vec();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let canonical = serde_json::to_vec(&sorted).unwrap_or_default();
    format!("\"mcp-tools-{}\"", fnv1a_128_hex(&canonical))
}

/// Builds the stateless MCP `2026-07-28` `server/discover` capability card.
#[must_use]
pub fn build_server_discover(tools: &[McpToolDescriptor]) -> ServerDiscoverResponse {
    ServerDiscoverResponse {
        protocol_version: MCP_PROTOCOL_VERSION.to_string(),
        server_name: "capstudio-mcp".to_string(),
        server_version: env!("CARGO_PKG_VERSION").to_string(),
        stateless: true,
        tools_cache: ToolsCachePolicy {
            etag: compute_tools_etag(tools),
            ttl_ms: DEFAULT_TOOLS_CACHE_TTL_MS,
            cache_scope: DEFAULT_TOOLS_CACHE_SCOPE.to_string(),
        },
        subscriptions_supported: true,
        extensions: vec![MCP_TASKS_EXTENSION_ID.to_string()],
    }
}

/// Builds the default CapStudio `server/discover` response using [`capstudio_mcp_tools`].
#[must_use]
pub fn capstudio_server_discover() -> ServerDiscoverResponse {
    build_server_discover(&capstudio_mcp_tools())
}

/// Evaluates a cacheable `tools/list` request against an optional `If-None-Match` ETag.
#[must_use]
pub fn handle_cacheable_tools_list(
    tools: &[McpToolDescriptor],
    if_none_match: Option<&str>,
) -> CachedToolsListResponse {
    let etag = compute_tools_etag(tools);
    let cache_hit = if_none_match.map(str::trim).is_some_and(|c| c == etag);
    let payload = if cache_hit {
        None
    } else {
        let mut sorted = tools.to_vec();
        sorted.sort_by(|a, b| a.name.cmp(&b.name));
        Some(sorted)
    };
    CachedToolsListResponse {
        etag,
        ttl_ms: DEFAULT_TOOLS_CACHE_TTL_MS,
        cache_scope: DEFAULT_TOOLS_CACHE_SCOPE.to_string(),
        not_modified: cache_hit,
        tools: payload,
    }
}

/// Applies a sequence of RFC 6902 tool patch steps against `timeline_state` atomically.
///
/// All steps are staged against a deep clone of `timeline_state`. If any step fails
/// validation or patch application, `timeline_state` is left completely untouched
/// (all-or-nothing rollback) and an error identifying the failing step is returned.
pub fn execute_atomic_tool_batch(
    timeline_state: &mut Value,
    steps: &[AtomicToolBatchStep],
) -> McpResult<AtomicBatchReport> {
    if steps.is_empty() {
        return Err(McpError::InvalidArgument("atomic tool batch must contain at least one step".into()));
    }
    let mut staged = timeline_state.clone();
    let mut touched_paths = BTreeSet::new();

    for (idx, step) in steps.iter().enumerate() {
        if step.tool_name.trim().is_empty() {
            return Err(McpError::InvalidArgument(format!("batch step {idx} has empty tool_name")));
        }
        if step.patch.0.is_empty() {
            return Err(McpError::InvalidArgument(format!("batch step {idx} (`{}`) has empty patch", step.tool_name)));
        }
        json_patch::patch(&mut staged, &step.patch.0).map_err(|err| {
            McpError::DryRunPatchFailed(format!("atomic batch rolled back at step {idx} (`{}`): {err}", step.tool_name))
        })?;
        for op in &step.patch.0 {
            touched_paths.insert(op.path().as_str().to_string());
        }
    }

    let final_bytes = serde_json::to_vec(&staged).unwrap_or_default();
    let state_etag = format!("\"state-{}\"", fnv1a_128_hex(&final_bytes));
    *timeline_state = staged;
    Ok(AtomicBatchReport {
        applied_steps: steps.len(),
        touched_paths: touched_paths.into_iter().collect(),
        state_etag,
    })
}

fn require_state(id: &str, actual: AsyncTaskState, expected: AsyncTaskState, action: &str) -> McpResult<()> {
    if actual != expected {
        return Err(McpError::InvalidArgument(format!("cannot {action} task `{id}` from state `{actual:?}`")));
    }
    Ok(())
}

fn require_non_terminal(id: &str, actual: AsyncTaskState, action: &str) -> McpResult<()> {
    if actual.is_terminal() {
        return Err(McpError::InvalidArgument(format!("cannot {action} terminal task `{id}` in state `{actual:?}`")));
    }
    Ok(())
}

fn fnv1a_128_hex(bytes: &[u8]) -> String {
    const FNV_OFFSET_BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const FNV_PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in bytes {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{hash:032x}")
}
