use std::path::Path;

use super::{
    verification_runner::{
        Gate, GateRepository, Verification, VerificationError, VerificationOutcome, verify_run,
    },
    workflow_engine::{AutonomyMode, RunStatus, WorkRun, WorkRunRepository},
    workspace_manager::{WorkspaceError, WorkspaceManager, git},
};
use crate::domain::{
    project::ProjectId,
    repositories::{RepositoryError, WorkItemRepository},
    work_item::WorkItemStatus,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeOutcome {
    /// Nobody is waiting in the queue.
    Idle,
    Merged,
    /// The rebase hit conflicts; `files` names them. The run is `Conflict`.
    Conflict {
        files: Vec<String>,
    },
    /// A required gate failed on the rebased code. The run is `Failed` and the card goes back to
    /// development.
    GateFailed {
        feedback: String,
    },
    /// Nothing was touched and the run stays queued: the project's folder is not ready for it.
    Blocked {
        reason: String,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum MergeError {
    #[error(transparent)]
    Storage(#[from] RepositoryError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error(transparent)]
    Verification(#[from] VerificationError),
}

pub struct MergeSettings<'a> {
    pub project_id: ProjectId,
    pub project_root: &'a Path,
    pub gates: Vec<Gate>,
    pub env: Vec<(String, String)>,
}

/// Merges the run that has waited longest: rebases it onto the project's branch, runs the gates
/// again on the result, and fast-forwards the branch. One run at a time, so each one is verified
/// against what the previous one left.
pub async fn advance_merge_queue<R>(
    repository: &R,
    workspaces: &WorkspaceManager,
    settings: MergeSettings<'_>,
) -> Result<MergeOutcome, MergeError>
where
    R: WorkRunRepository + GateRepository + WorkItemRepository,
{
    let Some(run) = repository.next_in_merge_queue(settings.project_id)? else {
        return Ok(MergeOutcome::Idle);
    };
    let (Some(worktree), Some(branch)) = (run.worktree_path.clone(), run.branch_name.clone())
    else {
        return Err(WorkspaceError::NoWorkspace.into());
    };
    let root = settings.project_root;

    let target = git(root, &["rev-parse", "--abbrev-ref", "HEAD"]).map_err(WorkspaceError::from)?;
    if target == "HEAD" {
        return Ok(blocked("the project's folder is not on a branch"));
    }
    let dirty = git(root, &["status", "--porcelain", "--untracked-files=no"])
        .map_err(WorkspaceError::from)?;
    if !dirty.is_empty() {
        return Ok(blocked("the project's folder has uncommitted changes"));
    }

    if git(&worktree, &["rebase", &target]).is_err() {
        let files = conflicted_files(&worktree);
        let _ = git(&worktree, &["rebase", "--abort"]);
        repository.set_run_status(run.id, RunStatus::Conflict)?;
        repository.set_pending_note(
            run.id,
            Some(&format!(
                "<rebase_conflict>Rebasing onto {target} conflicted in: {}</rebase_conflict>",
                files.join(", ")
            )),
        )?;
        return Ok(MergeOutcome::Conflict { files });
    }

    let verification = Verification {
        run: &run,
        autonomy: AutonomyMode::Autonomous,
        project_root: root,
        gates: settings.gates,
        max_fix_attempts: 0,
        env: settings.env,
    };
    let outcome = verify_run(repository, verification, |_| async { Ok(()) }).await?;
    if let VerificationOutcome::Failed { feedback } = outcome {
        send_back_to_development(repository, &run, &feedback)?;
        return Ok(MergeOutcome::GateFailed { feedback });
    }

    if let Err(error) = git(root, &["merge", "--ff-only", &branch]) {
        // Whatever moved the branch since the rebase, the next pass rebases again.
        repository.set_run_status(run.id, RunStatus::MergeQueued)?;
        return Ok(blocked(&error.to_string()));
    }
    repository.set_run_status(run.id, RunStatus::Completed)?;
    workspaces.cleanup_run(repository, root, &run)?;
    let _ = git(root, &["branch", "-d", &branch]);
    move_card(repository, &run, WorkItemStatus::Done)?;
    Ok(MergeOutcome::Merged)
}

fn blocked(reason: &str) -> MergeOutcome {
    MergeOutcome::Blocked {
        reason: reason.to_owned(),
    }
}

fn conflicted_files(worktree: &Path) -> Vec<String> {
    git(worktree, &["diff", "--name-only", "--diff-filter=U"])
        .map(|names| names.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

fn send_back_to_development<R>(
    repository: &R,
    run: &WorkRun,
    feedback: &str,
) -> Result<(), MergeError>
where
    R: WorkRunRepository + WorkItemRepository,
{
    repository.set_pending_note(
        run.id,
        Some(&format!(
            "<merge_gates_failed>The gates failed after rebasing onto the project's branch:\n{feedback}</merge_gates_failed>"
        )),
    )?;
    move_card(repository, run, WorkItemStatus::InProgress)
}

fn move_card(
    repository: &impl WorkItemRepository,
    run: &WorkRun,
    status: WorkItemStatus,
) -> Result<(), MergeError> {
    let Some(mut item) = repository.find_work_item(run.work_item_id)? else {
        return Ok(());
    };
    item.move_to(status);
    repository.save_work_item(&item)?;
    Ok(())
}
