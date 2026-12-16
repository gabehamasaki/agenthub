//! Where an agent works on a card: in a worktree of its own, when the project opted in.

use super::commit_changes::{CommitError, CommitScope, commit_changes};
use crate::{
    domain::{
        project::Project,
        repositories::{RepositoryError, WorkItemRepository},
        task::{Task, TaskStatus},
    },
    orchestration::{
        merge_queue::{MergeError, MergeSettings, advance_merge_queue},
        project_config::{ConfigError, max_fix_attempts, read_config, resolve_gates},
        verification_runner::{
            GateRepository, Verification, VerificationError, VerificationOutcome, verify_run,
        },
        workflow_engine::{
            NewRun, RunStatus, WorkRun, WorkRunRepository, WorkflowEngine, WorkflowError,
            WorkflowSettings,
        },
        workspace_manager::{WorkspaceError, WorkspaceManager, git, shared_env},
    },
};

/// The run that the task works in. Cards that are still being worked on keep their run from one
/// task to the next, so what a colleague did is there for whoever comes after. `None` when the
/// project did not opt in or the task has no card.
pub fn run_for_task<R: WorkRunRepository + WorkflowSettings>(
    repository: &R,
    workspaces: &WorkspaceManager,
    project: &Project,
    task: &Task,
    now: i64,
) -> Result<Option<WorkRun>, WorkflowError> {
    let Some(card) = task.work_item() else {
        return Ok(None);
    };
    if !repository.workflow_enabled(project.id())? {
        return Ok(None);
    }
    if let Some(run) = repository.working_run_of_item(card)? {
        repository.touch_run(run.id, now)?;
        return Ok(Some(run));
    }
    let engine = WorkflowEngine {
        repository,
        workspaces,
    };
    let run = NewRun {
        project_id: project.id(),
        work_item_id: card,
        agent_id: task.seat().agent_id,
    };
    Ok(Some(engine.start_run(project.path(), run, now)?))
}

/// What the end of the task means for its run. A task that passed the work on, or that is still
/// open, leaves the run as it is. A cancelled or failed task leaves a run that someone can reopen.
pub fn close_run<R: WorkRunRepository + WorkflowSettings>(
    repository: &R,
    workspaces: &WorkspaceManager,
    run: &WorkRun,
    task: &Task,
) -> Result<(), WorkflowError> {
    match task.status() {
        TaskStatus::Done if run.worktree_path.is_none() => {
            let engine = WorkflowEngine {
                repository,
                workspaces,
            };
            engine.finish_ask(run.id)
        }
        TaskStatus::Failed(_) => Ok(repository.set_run_status(run.id, RunStatus::Failed)?),
        TaskStatus::Cancelled => Ok(repository.set_run_status(run.id, RunStatus::Cancelled)?),
        _ => Ok(()),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FinishError {
    #[error(transparent)]
    Storage(#[from] RepositoryError),
    #[error(transparent)]
    Workflow(#[from] WorkflowError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error(transparent)]
    Verification(#[from] VerificationError),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Commit(#[from] CommitError),
    #[error(transparent)]
    Merge(#[from] MergeError),
    #[error("the gates still fail after {0} fixes:\n{1}")]
    GatesKeepFailing(u32, String),
}

/// What the agent's finished work needs next.
#[derive(Debug, PartialEq, Eq)]
pub enum Finish {
    /// A required gate failed and the agent has fixes left: this is what it is told.
    Fix(String),
    /// Verified and committed, now waiting for review, in the merge queue or already merged.
    Done,
}

/// The agent says it is done: the gates run in its worktree, and when they pass the work is
/// committed and goes to review, or to the merge queue when the card and project allow it by
/// themselves. `fixes` counts the tries already spent on this task.
pub async fn finish_run<R>(
    repository: &R,
    workspaces: &WorkspaceManager,
    project: &Project,
    run: &WorkRun,
    fixes: &mut u32,
    now: i64,
) -> Result<Finish, FinishError>
where
    R: WorkRunRepository + WorkflowSettings + GateRepository + WorkItemRepository,
{
    // `Ask` reads and writes nothing, so there is nothing to verify or to merge.
    let Some(worktree) = run.worktree_path.as_deref() else {
        return Ok(Finish::Done);
    };
    let root = project.path();
    let config = read_config(root)?;
    let gates = resolve_gates(
        root,
        config.as_ref(),
        repository.project_gates(project.id())?,
    );
    let verification = Verification {
        run,
        autonomy: repository.autonomy_of(run.work_item_id)?,
        project_root: root,
        gates: gates.clone(),
        max_fix_attempts: 0,
        env: shared_env(root),
    };
    let outcome = verify_run(repository, verification, |_| async { Ok(()) }).await?;
    if let VerificationOutcome::Failed { feedback } = outcome {
        let allowed = max_fix_attempts(config.as_ref());
        if *fixes >= allowed {
            return Err(FinishError::GatesKeepFailing(*fixes, feedback));
        }
        *fixes += 1;
        repository.set_fix_attempts(run.id, *fixes)?;
        repository.set_run_status(run.id, RunStatus::Running)?;
        return Ok(Finish::Fix(feedback));
    }

    let changed = !git(worktree, &["status", "--porcelain"])
        .map_err(WorkspaceError::from)?
        .is_empty();
    if !changed {
        // The agent changed nothing, so there is nothing to review.
        repository.set_run_status(run.id, RunStatus::Completed)?;
        workspaces.cleanup_run(repository, root, run)?;
        return Ok(Finish::Done);
    }
    let title = repository
        .find_work_item(run.work_item_id)?
        .map_or_else(|| "work".to_owned(), |item| item.title().to_owned());
    commit_changes(
        repository,
        project.id(),
        root,
        CommitScope::Run(run.id),
        &title,
    )?;
    let engine = WorkflowEngine {
        repository,
        workspaces,
    };
    if engine.route_verified_run(run.id, now)? == RunStatus::MergeQueued {
        let settings = MergeSettings {
            project_id: project.id(),
            project_root: root,
            gates,
            env: shared_env(root),
        };
        // A merge that is blocked or conflicted stays in the queue with its note for the agent.
        advance_merge_queue(repository, workspaces, settings).await?;
    }
    Ok(Finish::Done)
}
