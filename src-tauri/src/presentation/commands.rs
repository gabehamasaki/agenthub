use std::{path::PathBuf, sync::Arc};

use tauri::State;
use uuid::Uuid;

use super::{
    dto::{
        AgentDto, AgentInput, ContextUsageDto, EntryDto, LiveAgentDto, ModelChoiceDto, ModelDto,
        NewMemberInput, PlanLimitDto, ProjectBriefDto, ProjectDto, PromptDto, ProposalDto,
        ProviderDto, TaskDto, TeamChoiceInput, TeamDto,
    },
    error::CommandError,
    events::TauriEvents,
};
use crate::{
    application::{self, ports::PlanAccounts, task_runner::TaskRunner},
    domain::{
        agent::AgentId,
        agent_name,
        hiring::Proposal,
        project::ProjectId,
        repositories::{
            AgentRepository, ChatRepository, ConversationRepository, ProjectRepository,
            ProposalRepository, TaskRepository, TeamRepository,
        },
        seat::Seat,
        task::TaskId,
        team::TeamId,
    },
    infrastructure::{acp::AcpRuntime, models::CliModels, plans::CliPlans, sqlite::SqliteDatabase},
};

pub type OfficeRunner = TaskRunner<SqliteDatabase, AcpRuntime, TauriEvents>;

fn seat(project_id: Uuid, agent_id: Uuid) -> Seat {
    Seat {
        project_id: ProjectId(project_id),
        agent_id: AgentId(agent_id),
    }
}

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
    team: TeamChoiceInput,
) -> Result<ProjectDto, CommandError> {
    let project = application::create_project::create_project(
        &**database,
        &**database,
        &name,
        path.into(),
        team.into(),
    )?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn change_team(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    team: TeamChoiceInput,
) -> Result<ProjectDto, CommandError> {
    let project = application::change_team::change_team(
        &**database,
        &**database,
        &**database,
        ProjectId(project_id),
        team.into(),
    )?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn list_teams(database: State<'_, Arc<SqliteDatabase>>) -> Result<Vec<TeamDto>, CommandError> {
    Ok(database.list_teams()?.into_iter().map(Into::into).collect())
}

/// `except` is the name on screen, so asking again always brings another one.
/// Without a team, the name is for the CEO.
#[tauri::command(async)]
pub fn suggest_agent_name(
    database: State<'_, Arc<SqliteDatabase>>,
    team_id: Option<Uuid>,
    except: String,
) -> Result<String, CommandError> {
    let team = match team_id {
        Some(team_id) => database.list_by_team(TeamId(team_id))?,
        None => Vec::new(),
    };
    let ceo = database.find_ceo()?;
    let mut taken: Vec<&str> = team
        .iter()
        .chain(&ceo)
        .map(|agent| agent.profile().name.as_str())
        .collect();
    taken.push(&except);
    Ok(agent_name::suggest_name(&taken))
}

#[tauri::command(async)]
pub fn find_ceo(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Option<AgentDto>, CommandError> {
    Ok(database.find_ceo()?.map(Into::into))
}

#[tauri::command(async)]
pub fn create_ceo(
    database: State<'_, Arc<SqliteDatabase>>,
    name: String,
    provider: ProviderDto,
    model: Option<ModelChoiceDto>,
) -> Result<AgentDto, CommandError> {
    let ceo = application::create_ceo::create_ceo(
        &**database,
        name,
        provider.into(),
        model.map(Into::into),
    )?;
    Ok(ceo.into())
}

#[tauri::command(async)]
pub fn list_agents(
    database: State<'_, Arc<SqliteDatabase>>,
    team_id: Uuid,
) -> Result<Vec<AgentDto>, CommandError> {
    let agents = database.list_by_team(TeamId(team_id))?;
    Ok(agents.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn create_agent(
    database: State<'_, Arc<SqliteDatabase>>,
    team_id: Uuid,
    agent: AgentInput,
) -> Result<AgentDto, CommandError> {
    let manager = agent.reports_to.map(AgentId);
    let created = application::create_agent::create_agent(
        &**database,
        &**database,
        TeamId(team_id),
        agent.profile.into(),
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
        agent.profile.into(),
        manager,
    )?;
    Ok(updated.into())
}

#[tauri::command(async)]
pub fn describe_project(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    brief: ProjectBriefDto,
) -> Result<ProjectDto, CommandError> {
    let ProjectBriefDto { kind, scope, tags } = brief;
    let project = application::describe_project::describe_project(
        &**database,
        ProjectId(project_id),
        &kind,
        &scope,
        &tags,
    )?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn list_candidates(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<ProposalDto, CommandError> {
    Ok(database.proposal_of(ProjectId(project_id))?.into())
}

#[tauri::command(async)]
pub fn discard_proposal(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<(), CommandError> {
    Ok(database.save_proposal(ProjectId(project_id), &Proposal::default())?)
}

#[tauri::command(async)]
pub fn hire_team(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    new_team: Option<String>,
    members: Vec<NewMemberInput>,
) -> Result<(), CommandError> {
    Ok(application::hire_team::hire_team(
        &**database,
        ProjectId(project_id),
        new_team.as_deref(),
        members.into_iter().map(Into::into).collect(),
    )?)
}

#[tauri::command(async)]
pub fn list_prompts(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Vec<PromptDto>, CommandError> {
    let prompts = application::prompts::list_prompts(&**database)?;
    Ok(prompts.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn save_prompt(
    database: State<'_, Arc<SqliteDatabase>>,
    id: String,
    text: String,
) -> Result<(), CommandError> {
    Ok(application::prompts::save_prompt(&**database, &id, &text)?)
}

#[tauri::command(async)]
pub fn reset_prompt(
    database: State<'_, Arc<SqliteDatabase>>,
    id: String,
) -> Result<(), CommandError> {
    Ok(application::prompts::reset_prompt(&**database, &id)?)
}

#[tauri::command(async)]
pub fn list_documents(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<String>, CommandError> {
    let project_id = ProjectId(project_id);
    Ok(application::documents::list_documents(
        &**database,
        project_id,
    )?)
}

#[tauri::command(async)]
pub fn find_project_files(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    query: String,
) -> Result<Vec<String>, CommandError> {
    let project_id = ProjectId(project_id);
    Ok(application::documents::find_files(
        &**database,
        project_id,
        &query,
    )?)
}

#[tauri::command(async)]
pub fn read_document(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    path: PathBuf,
) -> Result<String, CommandError> {
    let project_id = ProjectId(project_id);
    Ok(application::documents::read_document(
        &**database,
        project_id,
        &path,
    )?)
}

#[tauri::command(async)]
pub fn list_tasks(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    agent_id: Uuid,
) -> Result<Vec<TaskDto>, CommandError> {
    let tasks = database.tasks_of(seat(project_id, agent_id))?;
    Ok(tasks.iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn list_entries(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    agent_id: Uuid,
) -> Result<Vec<EntryDto>, CommandError> {
    let seat = seat(project_id, agent_id);
    let entries = database.entries_of(seat)?;
    Ok(entries
        .iter()
        .map(|entry| EntryDto::new(seat, entry))
        .collect())
}

#[tauri::command]
pub async fn assign_task(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    agent_id: Uuid,
    description: String,
) -> Result<TaskDto, CommandError> {
    let task = runner.assign_task(seat(project_id, agent_id), &description)?;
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
        .map(|chat| ContextUsageDto::new(chat.seat, chat.context))
        .collect())
}

#[tauri::command(async)]
pub fn answer_permission(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    agent_id: Uuid,
    permission_id: u64,
    option_id: String,
) -> Result<(), CommandError> {
    Ok(runner.answer_permission(seat(project_id, agent_id), permission_id, option_id)?)
}

#[tauri::command]
pub async fn list_models(
    models: State<'_, CliModels>,
    provider: ProviderDto,
) -> Result<Vec<ModelDto>, CommandError> {
    let models = models.list(provider.into()).await?;
    Ok(models.into_iter().map(Into::into).collect())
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
