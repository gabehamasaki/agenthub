use tauri::State;
use uuid::Uuid;

use super::{
    dto::{AgentDto, AgentInput, ProjectDto},
    error::CommandError,
};
use crate::{
    application,
    domain::{
        agent::AgentId,
        project::ProjectId,
        repositories::{AgentRepository, ProjectRepository},
    },
    infrastructure::sqlite::SqliteDatabase,
};

#[tauri::command(async)]
pub fn list_projects(database: State<'_, SqliteDatabase>) -> Result<Vec<ProjectDto>, CommandError> {
    Ok(database.list()?.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn create_project(
    database: State<'_, SqliteDatabase>,
    name: String,
    path: String,
) -> Result<ProjectDto, CommandError> {
    let project =
        application::create_project::create_project(database.inner(), &name, path.into())?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn list_agents(
    database: State<'_, SqliteDatabase>,
    project_id: Uuid,
) -> Result<Vec<AgentDto>, CommandError> {
    let agents = database.list_by_project(ProjectId(project_id))?;
    Ok(agents.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn create_agent(
    database: State<'_, SqliteDatabase>,
    project_id: Uuid,
    agent: AgentInput,
) -> Result<AgentDto, CommandError> {
    let manager = agent.reports_to.map(AgentId);
    let created = application::create_agent::create_agent(
        database.inner(),
        database.inner(),
        ProjectId(project_id),
        agent.into(),
        manager,
    )?;
    Ok(created.into())
}

#[tauri::command(async)]
pub fn update_agent(
    database: State<'_, SqliteDatabase>,
    agent_id: Uuid,
    agent: AgentInput,
) -> Result<AgentDto, CommandError> {
    let manager = agent.reports_to.map(AgentId);
    let updated = application::update_agent::update_agent(
        database.inner(),
        AgentId(agent_id),
        agent.into(),
        manager,
    )?;
    Ok(updated.into())
}
