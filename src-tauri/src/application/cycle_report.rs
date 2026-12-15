use crate::domain::{
    agent::Agent,
    conversation::Entry,
    repositories::{
        AgentRepository, ConversationRepository, RepositoryError, TaskRepository, UsageRepository,
    },
    task::{Task, TaskId},
    usage::TokenSpend,
};

#[derive(Debug, thiserror::Error)]
pub enum CycleReportError {
    #[error("task not found")]
    TaskNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// One task of the cycle, with who did it and what they did.
pub struct ReportedTask {
    pub task: Task,
    /// `None` when the agent left the team.
    pub agent: Option<Agent>,
    pub entries: Vec<Entry>,
    pub spends: Vec<TokenSpend>,
}

/// Everything done for the request the user made, from any task of it: the user's task first,
/// then each delegated task followed by what it delegated in turn.
pub fn cycle_report(
    store: &(impl TaskRepository + AgentRepository + ConversationRepository + UsageRepository),
    task_id: TaskId,
) -> Result<Vec<ReportedTask>, CycleReportError> {
    let mut root = store
        .find_task(task_id)?
        .ok_or(CycleReportError::TaskNotFound)?;
    while let Some(origin) = root.origin() {
        let Some(delegator) = store.find_task(origin.task_id)? else {
            break;
        };
        root = delegator;
    }
    let mut report = Vec::new();
    add_with_delegated(store, root, &mut report)?;
    Ok(report)
}

fn add_with_delegated(
    store: &(impl TaskRepository + AgentRepository + ConversationRepository + UsageRepository),
    task: Task,
    report: &mut Vec<ReportedTask>,
) -> Result<(), RepositoryError> {
    let delegated = store.tasks_delegated_from(task.id())?;
    let entries = store
        .entries_of(task.seat())?
        .into_iter()
        .filter(|entry| entry.task_id == task.id())
        .collect();
    let spends = store.spends_of_task(task.id())?;
    report.push(ReportedTask {
        spends,
        agent: AgentRepository::find(store, task.seat().agent_id)?,
        task,
        entries,
    });
    for child in delegated {
        add_with_delegated(store, child, report)?;
    }
    Ok(())
}
