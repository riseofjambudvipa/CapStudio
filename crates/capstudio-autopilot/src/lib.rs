// SPDX-License-Identifier: Apache-2.0

//! End-to-end autonomous creator pipeline orchestrator (Topic -> Script -> Storyboard ->
//! Code-to-Video -> Voice/Captions -> Render -> Thumbnail -> C2PA -> Approval Gate).

pub mod error;
pub mod pipeline;

pub use error::{AutopilotError, AutopilotResult};
pub use pipeline::{
    AutopilotJobRunner, AutopilotJobSpec, DeterministicDryRunExecutor, JobLifecycleState,
    PipelineStage, PipelineStageExecutor, StageCheckpoint,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_spec() -> AutopilotJobSpec {
        AutopilotJobSpec {
            job_id: "auto_2026_01".to_owned(),
            topic_title: "Why Pure-Rust Video Editing Beats Legacy Suites".to_owned(),
            target_duration_sec: 45,
            max_llm_tokens_budget: 2_000,
            require_human_approval: true,
            target_platforms: vec!["YouTube Shorts".to_owned(), "Instagram Reels".to_owned()],
        }
    }

    #[test]
    fn pipeline_runs_all_eight_stages_pauses_at_approval_gate_and_approves_cleanly() {
        let mut runner = AutopilotJobRunner::new(sample_spec()).expect("valid runner");
        let mut executor = DeterministicDryRunExecutor::default();

        // Negative: cannot approve before production stages complete.
        assert!(matches!(
            runner.approve_for_publish(),
            Err(AutopilotError::InvalidStageTransition { .. })
        ));

        let gate_state = runner.run_until_gate(&mut executor).expect("runs to gate");
        assert_eq!(*gate_state, JobLifecycleState::AwaitingHumanApproval);
        assert_eq!(runner.checkpoints().len(), 8);
        assert_eq!(runner.total_tokens_used(), 1_100);
        assert_eq!(
            runner.checkpoints().last().expect("last").stage,
            PipelineStage::C2paSigned
        );

        runner.approve_for_publish().expect("human approves");
        assert_eq!(*runner.state(), JobLifecycleState::ApprovedReadyToPublish);
    }

    #[test]
    fn pipeline_resumes_from_last_checkpoint_after_transient_render_failure() {
        struct FlakyRenderExecutor {
            failed_once: bool,
            runs: Vec<PipelineStage>,
        }
        impl PipelineStageExecutor for FlakyRenderExecutor {
            fn execute_stage(
                &mut self,
                stage: PipelineStage,
                spec: &AutopilotJobSpec,
            ) -> AutopilotResult<StageCheckpoint> {
                self.runs.push(stage);
                if stage == PipelineStage::Rendered && !self.failed_once {
                    self.failed_once = true;
                    return Err(AutopilotError::StageExecutionFailed {
                        stage: stage.as_str(),
                        reason: "transient GPU device reset".to_owned(),
                    });
                }
                Ok(StageCheckpoint {
                    stage,
                    output_summary: format!("ok: {}", spec.job_id),
                    tokens_used: 100,
                })
            }
        }

        let mut runner = AutopilotJobRunner::new(sample_spec()).expect("valid runner");
        let mut executor = FlakyRenderExecutor {
            failed_once: false,
            runs: Vec::new(),
        };

        let first_attempt = runner.run_until_gate(&mut executor);
        assert!(matches!(
            first_attempt,
            Err(AutopilotError::StageExecutionFailed {
                stage: "rendered",
                ..
            })
        ));
        assert_eq!(runner.checkpoints().len(), 5);

        // Resume: earlier 5 stages are NOT re-executed; only Rendered, Thumbnail, C2PA run.
        let resumed = runner.run_until_gate(&mut executor).expect("resume succeeds");
        assert_eq!(*resumed, JobLifecycleState::AwaitingHumanApproval);
        assert_eq!(runner.checkpoints().len(), 8);
        assert_eq!(executor.runs.len(), 9); // 5 ok + 1 failed Render + 3 resumed stages.
    }

    #[test]
    fn pipeline_enforces_token_budget_and_rejects_invalid_job_specs() {
        let mut tight_budget = sample_spec();
        tight_budget.max_llm_tokens_budget = 500;
        let mut runner = AutopilotJobRunner::new(tight_budget).expect("valid runner");
        let mut executor = DeterministicDryRunExecutor::default();

        assert!(matches!(
            runner.run_until_gate(&mut executor),
            Err(AutopilotError::TokenBudgetExceeded {
                used_tokens: 800,
                max_tokens: 500
            })
        ));

        let mut bad_spec = sample_spec();
        bad_spec.target_duration_sec = 0;
        assert!(matches!(
            AutopilotJobRunner::new(bad_spec),
            Err(AutopilotError::InvalidJobSpec { .. })
        ));
    }
}
