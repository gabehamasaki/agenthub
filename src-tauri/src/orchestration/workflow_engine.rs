use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::workspace_manager::{WorkspaceError, WorkspaceManager, git};
use crate::domain::{
    agent::AgentId, project::ProjectId, repositories::RepositoryError, work_item::WorkItemId,
};

/// How much the agent may do on its own. `Ask` only answers: no workspace, gates or pull request.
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
    /// Every run of the card, the newest first.
    fn runs_of_item(&self, item: WorkItemId) -> Result<Vec<WorkRun>, RepositoryError>;
    /// The run of the card that the agent is still working on, if any: one that waits for review
    /// or in the merge queue is finished work, and new work starts a run of its own.
    fn working_run_of_item(&self, item: WorkItemId) -> Result<Option<WorkRun>, RepositoryError>;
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

    /// `now` is in unix seconds. A run that stops touching itself is a stalled one.
    fn touch_run(&self, id: Uuid, now: i64) -> Result<(), RepositoryError>;
    /// Runs that hold a slot of the scheduler: provisioning, running or verifying.
    fn active_run_count(&self, project_id: ProjectId) -> Result<usize, RepositoryError>;
    /// Running runs whose last activity came before `quiet_since`.
    fn stalled_runs(
        &self,
        project_id: ProjectId,
        quiet_since: i64,
    ) -> Result<Vec<WorkRun>, RepositoryError>;
    fn queue_for_merge(&self, id: Uuid, now: i64) -> Result<(), RepositoryError>;
    /// The run that waited longest in the merge queue.
    fn next_in_merge_queue(
        &self,
        project_id: ProjectId,
    ) -> Result<Option<WorkRun>, RepositoryError>;

    fn protected_paths(&self, project_id: ProjectId) -> Result<Vec<String>, RepositoryError>;
    fn set_protected_paths(
        &self,
        project_id: ProjectId,
        patterns: &[String],
    ) -> Result<(), RepositoryError>;
}

/// What a project and its cards allow the engine to do.
pub trait WorkflowSettings {
    /// `Supervised` unless the card says otherwise.
    fn autonomy_of(&self, item: WorkItemId) -> Result<AutonomyMode, RepositoryError>;
    fn set_autonomy(&self, item: WorkItemId, mode: AutonomyMode) -> Result<(), RepositoryError>;
    /// Marks a card as one of the cards a playbook created.
    fn set_playbook_id(&self, item: WorkItemId, playbook_id: &str) -> Result<(), RepositoryError>;
    fn playbook_of(&self, item: WorkItemId) -> Result<Option<String>, RepositoryError>;
    /// Off unless the user turned it on: tasks about cards then get a run and a worktree.
    fn workflow_enabled(&self, project_id: ProjectId) -> Result<bool, RepositoryError>;
    fn set_workflow_enabled(
        &self,
        project_id: ProjectId,
        enabled: bool,
    ) -> Result<(), RepositoryError>;
    /// Off unless the user turned it on.
    fn auto_merge_enabled(&self, project_id: ProjectId) -> Result<bool, RepositoryError>;
    fn set_auto_merge_enabled(
        &self,
        project_id: ProjectId,
        enabled: bool,
    ) -> Result<(), RepositoryError>;
}

#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error(transparent)]
    Storage(#[from] RepositoryError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error("there is no such run")]
    NoSuchRun,
    #[error("a run that is {0} cannot do that")]
    WrongStatus(&'static str),
}

/// How a failed run comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reopen {
    /// Keeps the worktree and what the agent already did; only the fix counter starts again.
    SameWorktree,
    /// Throws the worktree away and starts from the project's current commit.
    FreshWorktree,
}

pub struct WorkflowEngine<'a, R> {
    pub repository: &'a R,
    pub workspaces: &'a WorkspaceManager,
}

impl<R: WorkRunRepository + WorkflowSettings> WorkflowEngine<'_, R> {
    /// Opens a run for a card. `Ask` gets no worktree: it reads, answers and writes nothing.
    pub fn start_run(
        &self,
        project_root: &Path,
        run: NewRun,
        now: i64,
    ) -> Result<WorkRun, WorkflowError> {
        let mode = self.repository.autonomy_of(run.work_item_id)?;
        let id = Uuid::new_v4();
        let (branch_name, base_commit, worktree_path) = match mode {
            AutonomyMode::Ask => (None, None, None),
            _ => {
                let workspace = self.workspaces.provision(project_root, id)?;
                (
                    Some(workspace.branch),
                    Some(workspace.base_commit),
                    Some(workspace.path),
                )
            }
        };
        let run = WorkRun {
            id,
            project_id: run.project_id,
            work_item_id: run.work_item_id,
            agent_id: run.agent_id,
            variant_label: None,
            branch_name,
            base_commit,
            worktree_path,
            status: RunStatus::Running,
            fix_attempts: 0,
        };
        self.repository.save_run(&run)?;
        self.repository.touch_run(id, now)?;
        Ok(run)
    }

    /// An `Ask` run ends with the answer the agent reported. The card is not moved.
    pub fn finish_ask(&self, run_id: Uuid) -> Result<(), WorkflowError> {
        let run = self.find(run_id)?;
        if run.worktree_path.is_some() {
            return Err(WorkflowError::WrongStatus(run.status.key()));
        }
        self.repository
            .set_run_status(run_id, RunStatus::Completed)?;
        Ok(())
    }

    /// Brings a `Failed` run back to `Running`.
    pub fn reopen(
        &self,
        project_root: &Path,
        run_id: Uuid,
        how: Reopen,
        now: i64,
    ) -> Result<WorkRun, WorkflowError> {
        let mut run = self.find(run_id)?;
        if run.status != RunStatus::Failed {
            return Err(WorkflowError::WrongStatus(run.status.key()));
        }
        if how == Reopen::FreshWorktree {
            if run.worktree_path.is_some() {
                self.workspaces
                    .cleanup_run(self.repository, project_root, &run)?;
            }
            // The new worktree takes the same branch name, so the abandoned branch goes.
            if let Some(branch) = &run.branch_name {
                let _ = git(project_root, &["branch", "-D", branch]);
            }
            let workspace = self.workspaces.provision(project_root, run.id)?;
            run.branch_name = Some(workspace.branch);
            run.base_commit = Some(workspace.base_commit);
            run.worktree_path = Some(workspace.path);
        }
        if run.worktree_path.is_none() {
            return Err(WorkspaceError::NoWorkspace.into());
        }
        run.fix_attempts = 0;
        run.status = RunStatus::Running;
        self.repository.save_run(&run)?;
        self.repository.touch_run(run.id, now)?;
        Ok(run)
    }

    /// After the gates pass: a merge by itself needs the card to be `Autonomous` and the project
    /// to have opted in. Anything else waits for a person.
    pub fn route_verified_run(&self, run_id: Uuid, now: i64) -> Result<RunStatus, WorkflowError> {
        let run = self.find(run_id)?;
        let autonomous = self.repository.autonomy_of(run.work_item_id)? == AutonomyMode::Autonomous;
        if autonomous && self.repository.auto_merge_enabled(run.project_id)? {
            self.repository.queue_for_merge(run_id, now)?;
            return Ok(RunStatus::MergeQueued);
        }
        self.repository
            .set_run_status(run_id, RunStatus::AwaitingReview)?;
        Ok(RunStatus::AwaitingReview)
    }

    /// The person approved a run that waited for review.
    pub fn approve_merge(&self, run_id: Uuid, now: i64) -> Result<(), WorkflowError> {
        let run = self.find(run_id)?;
        if run.status != RunStatus::AwaitingReview {
            return Err(WorkflowError::WrongStatus(run.status.key()));
        }
        self.repository.queue_for_merge(run_id, now)?;
        Ok(())
    }

    /// Fails the runs whose agent has been quiet for too long, so that a person can reopen them.
    pub fn fail_stalled_runs(
        &self,
        project_id: ProjectId,
        now: i64,
        quiet_for_secs: i64,
    ) -> Result<Vec<WorkRun>, WorkflowError> {
        let stalled = self
            .repository
            .stalled_runs(project_id, now - quiet_for_secs)?;
        for run in &stalled {
            self.repository.set_run_status(run.id, RunStatus::Failed)?;
            self.repository.set_pending_note(
                run.id,
                Some("<run_stalled>The agent stopped answering, so the run was failed.</run_stalled>"),
            )?;
        }
        Ok(stalled)
    }

    fn find(&self, run_id: Uuid) -> Result<WorkRun, WorkflowError> {
        self.repository
            .find_run(run_id)?
            .ok_or(WorkflowError::NoSuchRun)
    }
}

pub struct NewRun {
    pub project_id: ProjectId,
    pub work_item_id: WorkItemId,
    pub agent_id: AgentId,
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
