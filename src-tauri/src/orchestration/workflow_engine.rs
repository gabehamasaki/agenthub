use std::path::PathBuf;

use uuid::Uuid;

use crate::domain::{
    agent::AgentId, project::ProjectId, repositories::RepositoryError, work_item::WorkItemId,
};

/// How much the agent may do on its own. Only the first two keys are read by the engine so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutonomyMode {
    Ask,
    Plan,
    Supervised,
    Autonomous,
}

impl AutonomyMode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Plan => "plan",
            Self::Supervised => "supervised",
            Self::Autonomous => "autonomous",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        [Self::Ask, Self::Plan, Self::Supervised, Self::Autonomous]
            .into_iter()
            .find(|mode| mode.key() == key)
    }
}

/// The technical state of a run, under the stage of its card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Queued,
    Planning,
    AwaitingPlanApproval,
    ProvisioningWorkspace,
    Running,
    AwaitingPeerApproval,
    WaitingForPeer,
    PausedByHuman,
    Verifying,
    AwaitingReview,
    MergeQueued,
    Conflict,
    Completed,
    Failed,
    Cancelled,
}

impl RunStatus {
    const ALL: [Self; 15] = [
        Self::Queued,
        Self::Planning,
        Self::AwaitingPlanApproval,
        Self::ProvisioningWorkspace,
        Self::Running,
        Self::AwaitingPeerApproval,
        Self::WaitingForPeer,
        Self::PausedByHuman,
        Self::Verifying,
        Self::AwaitingReview,
        Self::MergeQueued,
        Self::Conflict,
        Self::Completed,
        Self::Failed,
        Self::Cancelled,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Planning => "planning",
            Self::AwaitingPlanApproval => "awaiting_plan_approval",
            Self::ProvisioningWorkspace => "provisioning_workspace",
            Self::Running => "running",
            Self::AwaitingPeerApproval => "awaiting_peer_approval",
            Self::WaitingForPeer => "waiting_for_peer",
            Self::PausedByHuman => "paused_by_human",
            Self::Verifying => "verifying",
            Self::AwaitingReview => "awaiting_review",
            Self::MergeQueued => "merge_queued",
            Self::Conflict => "conflict",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.key() == key)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkRun {
    pub id: Uuid,
    pub project_id: ProjectId,
    pub work_item_id: WorkItemId,
    pub agent_id: AgentId,
    pub variant_label: Option<String>,
    pub branch_name: Option<String>,
    pub base_commit: Option<String>,
    pub worktree_path: Option<PathBuf>,
    pub status: RunStatus,
    pub fix_attempts: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunCheckpoint {
    pub id: Uuid,
    pub run_id: Uuid,
    pub step_index: u32,
    pub git_tree_oid: String,
    pub label: String,
}

/// A worktree that could not be removed yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingCleanup {
    pub run_id: Uuid,
    pub project_path: PathBuf,
    pub worktree_path: PathBuf,
}

pub trait WorkRunRepository {
    fn save_run(&self, run: &WorkRun) -> Result<(), RepositoryError>;
    fn find_run(&self, id: Uuid) -> Result<Option<WorkRun>, RepositoryError>;
    fn set_run_status(&self, id: Uuid, status: RunStatus) -> Result<(), RepositoryError>;
    fn set_fix_attempts(&self, id: Uuid, attempts: u32) -> Result<(), RepositoryError>;

    /// Takes the next step number of the run.
    fn add_checkpoint(
        &self,
        run_id: Uuid,
        git_tree_oid: &str,
        label: &str,
    ) -> Result<RunCheckpoint, RepositoryError>;
    /// Oldest first.
    fn list_checkpoints(&self, run_id: Uuid) -> Result<Vec<RunCheckpoint>, RepositoryError>;

    /// What the agent's next turn must be told. `None` clears it.
    fn set_pending_note(&self, run_id: Uuid, note: Option<&str>) -> Result<(), RepositoryError>;
    /// Reads the note and clears it, so that it is told once.
    fn take_pending_note(&self, run_id: Uuid) -> Result<Option<String>, RepositoryError>;

    fn mark_cleanup_pending(&self, run_id: Uuid) -> Result<(), RepositoryError>;
    /// The worktree is gone: forget its path.
    fn finish_cleanup(&self, run_id: Uuid) -> Result<(), RepositoryError>;
    fn runs_pending_cleanup(&self) -> Result<Vec<PendingCleanup>, RepositoryError>;

    fn protected_paths(&self, project_id: ProjectId) -> Result<Vec<String>, RepositoryError>;
    fn set_protected_paths(
        &self,
        project_id: ProjectId,
        patterns: &[String],
    ) -> Result<(), RepositoryError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_reads_back_from_its_key() {
        for status in RunStatus::ALL {
            assert_eq!(RunStatus::from_key(status.key()), Some(status));
        }
        assert_eq!(RunStatus::from_key("nope"), None);
    }

    #[test]
    fn autonomy_modes_read_back_from_their_keys() {
        for mode in [
            AutonomyMode::Ask,
            AutonomyMode::Plan,
            AutonomyMode::Supervised,
            AutonomyMode::Autonomous,
        ] {
            assert_eq!(AutonomyMode::from_key(mode.key()), Some(mode));
        }
    }
}
