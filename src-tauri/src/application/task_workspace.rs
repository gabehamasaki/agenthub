//! Where an agent works on a card: in a worktree of its own, when the project opted in.

use crate::{
    domain::{
        project::Project,
        task::{Task, TaskStatus},
    },
    orchestration::{
        workflow_engine::{
            NewRun, RunStatus, WorkRun, WorkRunRepository, WorkflowEngine, WorkflowError,
            WorkflowSettings,
        },
        workspace_manager::WorkspaceManager,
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
