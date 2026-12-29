// SPDX-License-Identifier: Apache-2.0

//! Deterministic 9-stage autonomous creator pipeline with checkpoint resume, token budget guard,
//! and mandatory human-in-the-loop approval gate.

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};

/// Ordered stages of the CapStudio Autonomous Creator Pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PipelineStage {
    TopicSelected,
    ScriptDrafted,
    StoryboardPlanned,
    Code2VideoCompiled,
    VoiceAndCaptionsSynced,
    Rendered,
    ThumbnailGenerated,
    C2paSigned,
}

impl PipelineStage {
    /// Complete ordered list of production stages executed before the human approval gate.
    pub const ALL_PRODUCTION_STAGES: [Self; 8] = [
        Self::TopicSelected,
        Self::ScriptDrafted,
        Self::StoryboardPlanned,
        Self::Code2VideoCompiled,
        Self::VoiceAndCaptionsSynced,
        Self::Rendered,
        Self::ThumbnailGenerated,
        Self::C2paSigned,
    ];

    /// Stable stage identifier for checkpoints and audit trails.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TopicSelected => "topic_selected",
            Self::ScriptDrafted => "script_drafted",
            Self::StoryboardPlanned => "storyboard_planned",
            Self::Code2VideoCompiled => "code2video_compiled",
            Self::VoiceAndCaptionsSynced => "voice_and_captions_synced",
            Self::Rendered => "rendered",
            Self::ThumbnailGenerated => "thumbnail_generated",
            Self::C2paSigned => "c2pa_signed",
        }
    }
}

/// Terminal or paused status of an autopilot job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobLifecycleState {
    InProgress,
    AwaitingHumanApproval,
    ApprovedReadyToPublish,
    Rejected { reason: String },
}

/// Input specification for an autonomous video production job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutopilotJobSpec {
    pub job_id: String,
    pub topic_title: String,
    pub target_duration_sec: u32,
    pub max_llm_tokens_budget: u32,
    pub require_human_approval: bool,
    pub target_platforms: Vec<String>,
}

impl AutopilotJobSpec {
    /// Validates job bounds prior to execution.
    pub fn validate(&self) -> AutopilotResult<()> {
        if self.job_id.trim().is_empty() {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "job_id must not be empty",
            });
        }
        if self.topic_title.trim().is_empty() {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "topic_title must not be empty",
            });
        }
        if self.target_duration_sec == 0 || self.target_duration_sec > 3_600 {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "target_duration_sec must be in 1..=3600",
            });
        }
        if self.max_llm_tokens_budget == 0 {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "max_llm_tokens_budget must be > 0",
            });
        }
        Ok(())
    }
}

/// Checkpoint record emitted by a completed pipeline stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageCheckpoint {
    pub stage: PipelineStage,
    pub output_summary: String,
    pub tokens_used: u32,
}

/// Trait implemented by production stage runners (cloud/local AI, compiler, render, C2PA).
pub trait PipelineStageExecutor {
    /// Executes a single production stage and returns its verifiable checkpoint.
    fn execute_stage(
        &mut self,
        stage: PipelineStage,
        spec: &AutopilotJobSpec,
    ) -> AutopilotResult<StageCheckpoint>;
}

/// Deterministic offline executor used for dry-run previews and headless verification.
#[derive(Debug, Default)]
pub struct DeterministicDryRunExecutor {
    pub executed_stages: Vec<PipelineStage>,
}

impl PipelineStageExecutor for DeterministicDryRunExecutor {
    fn execute_stage(
        &mut self,
        stage: PipelineStage,
        spec: &AutopilotJobSpec,
    ) -> AutopilotResult<StageCheckpoint> {
        self.executed_stages.push(stage);
        let tokens_used = match stage {
            PipelineStage::ScriptDrafted => 450,
            PipelineStage::StoryboardPlanned => 350,
            PipelineStage::Code2VideoCompiled => 300,
            _ => 0,
        };
        Ok(StageCheckpoint {
            stage,
            output_summary: format!("{}: {}", stage.as_str(), spec.topic_title),
            tokens_used,
        })
    }
}

/// Stateful, resumable orchestrator driving a single job from Topic to Human Approval Gate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutopilotJobRunner {
    spec: AutopilotJobSpec,
    checkpoints: Vec<StageCheckpoint>,
    total_tokens_used: u32,
    state: JobLifecycleState,
}

impl AutopilotJobRunner {
    /// Creates a validated `AutopilotJobRunner` ready to start from stage 1.
    pub fn new(spec: AutopilotJobSpec) -> AutopilotResult<Self> {
        spec.validate()?;
        Ok(Self {
            spec,
            checkpoints: Vec::new(),
            total_tokens_used: 0,
            state: JobLifecycleState::InProgress,
        })
    }

    /// Returns the current job lifecycle state.
    #[must_use]
    pub fn state(&self) -> &JobLifecycleState {
        &self.state
    }

    /// Returns all completed stage checkpoints in order.
    #[must_use]
    pub fn checkpoints(&self) -> &[StageCheckpoint] {
        &self.checkpoints
    }

    /// Returns cumulative LLM tokens consumed so far.
    #[must_use]
    pub const fn total_tokens_used(&self) -> u32 {
        self.total_tokens_used
    }

    /// Runs or resumes all remaining production stages up to `C2paSigned` and pauses at the
    /// human approval gate (or marks ready if `require_human_approval == false`).
    pub fn run_until_gate<E: PipelineStageExecutor>(
        &mut self,
        executor: &mut E,
    ) -> AutopilotResult<&JobLifecycleState> {
        if matches!(self.state, JobLifecycleState::Rejected { .. }) {
            return Err(AutopilotError::InvalidStageTransition {
                reason: "cannot run a rejected job",
            });
        }

        let start_idx = self.checkpoints.len();
        if start_idx > PipelineStage::ALL_PRODUCTION_STAGES.len() {
            return Err(AutopilotError::InvalidStageTransition {
                reason: "checkpoint count exceeds production stages",
            });
        }
        for &stage in &PipelineStage::ALL_PRODUCTION_STAGES[start_idx..] {
            let checkpoint = executor.execute_stage(stage, &self.spec)?;
            let next_tokens = self
                .total_tokens_used
                .saturating_add(checkpoint.tokens_used);
            if next_tokens > self.spec.max_llm_tokens_budget {
                return Err(AutopilotError::TokenBudgetExceeded {
                    used_tokens: next_tokens,
                    max_tokens: self.spec.max_llm_tokens_budget,
                });
            }
            self.total_tokens_used = next_tokens;
            self.checkpoints.push(checkpoint);
        }

        self.state = if self.spec.require_human_approval {
            JobLifecycleState::AwaitingHumanApproval
        } else {
            JobLifecycleState::ApprovedReadyToPublish
        };
        Ok(&self.state)
    }

    /// Approves a job that has completed all 8 production stages (including `C2paSigned`).
    pub fn approve_for_publish(&mut self) -> AutopilotResult<()> {
        if self.state != JobLifecycleState::AwaitingHumanApproval {
            return Err(AutopilotError::InvalidStageTransition {
                reason: "job must reach AwaitingHumanApproval after C2paSigned before approval",
            });
        }
        self.state = JobLifecycleState::ApprovedReadyToPublish;
        Ok(())
    }

    /// Rejects a draft job and records the creator's rejection reason.
    pub fn reject_draft(&mut self, reason: impl Into<String>) -> AutopilotResult<()> {
        if self.state == JobLifecycleState::ApprovedReadyToPublish {
            return Err(AutopilotError::InvalidStageTransition {
                reason: "cannot reject an already approved job",
            });
        }
        self.state = JobLifecycleState::Rejected {
            reason: reason.into(),
        };
        Ok(())
    }
}
