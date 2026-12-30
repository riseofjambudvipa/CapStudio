// SPDX-License-Identifier: Apache-2.0

//! Bounded in-memory async task orchestration types and state-transition guards for
//! the MCP `2026-07-28` `io.modelcontextprotocol/tasks` extension.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{McpError, McpResult};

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
        let max_retained = self.max_active_tasks.saturating_mul(8).max(64);
        if self.tasks.len() >= max_retained {
            let evict_id = self
                .tasks
                .iter()
                .find(|(_, t)| !matches!(t.state, AsyncTaskState::Queued | AsyncTaskState::Running))
                .map(|(k, _)| k.clone());
            if let Some(id) = evict_id {
                self.tasks.remove(&id);
            }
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

pub(crate) fn require_state(id: &str, actual: AsyncTaskState, expected: AsyncTaskState, action: &str) -> McpResult<()> {
    if actual != expected {
        return Err(McpError::InvalidArgument(format!("cannot {action} task `{id}` from state `{actual:?}`")));
    }
    Ok(())
}

pub(crate) fn require_non_terminal(id: &str, actual: AsyncTaskState, action: &str) -> McpResult<()> {
    if actual.is_terminal() {
        return Err(McpError::InvalidArgument(format!("cannot {action} terminal task `{id}` in state `{actual:?}`")));
    }
    Ok(())
}
