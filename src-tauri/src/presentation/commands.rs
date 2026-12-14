use std::sync::Arc;

use tauri::State;
use uuid::Uuid;

use super::{
    dto::{
        AgentDto, AgentInput, ContextUsageDto, EntryDto, LiveAgentDto, PlanLimitDto, ProjectDto,
        ProviderDto, TaskDto,
    },
    error::CommandError,
    events::TauriEvents,
};
use crate::{
    application::{self, ports::PlanAccounts, task_runner::TaskRunner},
    domain::{
        agent::AgentId,
        project::ProjectId,
        repositories::{
            AgentRepository, ChatRepository, ConversationRepository, ProjectRepository,
            TaskRepository,
        },
        task::TaskId,
    },
    infrastructure::{acp::AcpRuntime, plans::CliPlans, sqlite::SqliteDatabase},
};

pub type OfficeRunner = TaskRunner<SqliteDatabase, AcpRuntime, TauriEvents>;

#[tauri::command(async)]
pub fn list_projects(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Vec<ProjectDto>, CommandError> {
    Ok(database.list()?.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn create_project(
    database: State<'_, Arc<SqliteDatabase>>,
    name: String,
    path: String,
) -> Result<ProjectDto, CommandError> {
    let project = application::create_project::create_project(&**database, &name, path.into())?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn list_agents(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<AgentDto>, CommandError> {
    let agents = database.list_by_project(ProjectId(project_id))?;
    Ok(agents.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn create_agent(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    agent: AgentInput,
) -> Result<AgentDto, CommandError> {
    let manager = agent.reports_to.map(AgentId);
    let created = application::create_agent::create_agent(
        &**database,
        &**database,
        ProjectId(project_id),
        agent.try_into()?,
        manager,
    )?;
    Ok(created.into())
}

#[tauri::command(async)]
pub fn update_agent(
    database: State<'_, Arc<SqliteDatabase>>,
    agent_id: Uuid,
    agent: AgentInput,
) -> Result<AgentDto, CommandError> {
    let manager = agent.reports_to.map(AgentId);
    let updated = application::update_agent::update_agent(
        &**database,
        AgentId(agent_id),
        agent.try_into()?,
        manager,
    )?;
    Ok(updated.into())
}

#[tauri::command(async)]
pub fn list_tasks(
    database: State<'_, Arc<SqliteDatabase>>,
    agent_id: Uuid,
) -> Result<Vec<TaskDto>, CommandError> {
    let tasks = database.tasks_of(AgentId(agent_id))?;
    Ok(tasks.iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn list_entries(
    database: State<'_, Arc<SqliteDatabase>>,
    agent_id: Uuid,
) -> Result<Vec<EntryDto>, CommandError> {
    let agent_id = AgentId(agent_id);
    let entries = database.entries_of(agent_id)?;
    Ok(entries
        .iter()
        .map(|entry| EntryDto::new(agent_id, entry))
        .collect())
}

#[tauri::command]
pub async fn assign_task(
    runner: State<'_, Arc<OfficeRunner>>,
    agent_id: Uuid,
    description: String,
) -> Result<TaskDto, CommandError> {
    let task = runner.assign_task(AgentId(agent_id), &description)?;
    Ok((&task).into())
}

#[tauri::command(async)]
pub fn cancel_task(
    runner: State<'_, Arc<OfficeRunner>>,
    task_id: Uuid,
) -> Result<(), CommandError> {
    Ok(runner.cancel_task(TaskId(task_id))?)
}

#[tauri::command(async)]
pub fn list_working_agents(runner: State<'_, Arc<OfficeRunner>>) -> Vec<LiveAgentDto> {
    runner.working_agents().iter().map(Into::into).collect()
}

#[tauri::command(async)]
pub fn list_context_usage(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Vec<ContextUsageDto>, CommandError> {
    let chats = database.current_chats()?;
    Ok(chats
        .iter()
        .map(|chat| ContextUsageDto::new(chat.agent_id, chat.context))
        .collect())
}

#[tauri::command(async)]
pub fn answer_permission(
    runner: State<'_, Arc<OfficeRunner>>,
    agent_id: Uuid,
    permission_id: u64,
    option_id: String,
) -> Result<(), CommandError> {
    Ok(runner.answer_permission(AgentId(agent_id), permission_id, option_id)?)
}

#[tauri::command]
pub async fn list_plan_limits(
    plans: State<'_, CliPlans>,
    provider: ProviderDto,
) -> Result<Vec<PlanLimitDto>, CommandError> {
    let limits = plans.limits(provider.into()).await?;
    Ok(limits.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn start_login(
    plans: State<'_, CliPlans>,
    provider: ProviderDto,
) -> Result<String, CommandError> {
    Ok(plans.start_login(provider.into()).await?)
}

#[tauri::command]
pub async fn finish_login(
    plans: State<'_, CliPlans>,
    provider: ProviderDto,
    code: String,
) -> Result<(), CommandError> {
    Ok(plans.finish_login(provider.into(), &code).await?)
}
