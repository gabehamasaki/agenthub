use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::{
    agent::{Agent, AgentProfile, Outfit, Provider},
    project::Project,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    id: Uuid,
    name: String,
    path: String,
}

impl From<Project> for ProjectDto {
    fn from(project: Project) -> Self {
        Self {
            id: project.id().0,
            name: project.name().to_owned(),
            path: project.path().display().to_string(),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutfitDto {
    Leader,
    Dev,
    Qa,
    Designer,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderDto {
    Claude,
    Antigravity,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDto {
    id: Uuid,
    project_id: Uuid,
    name: String,
    role_title: String,
    instructions: String,
    outfit: OutfitDto,
    provider: ProviderDto,
    reports_to: Option<Uuid>,
}

impl From<Agent> for AgentDto {
    fn from(agent: Agent) -> Self {
        let profile = agent.profile().clone();
        Self {
            id: agent.id().0,
            project_id: agent.project_id().0,
            name: profile.name,
            role_title: profile.role_title,
            instructions: profile.instructions,
            outfit: match profile.outfit {
                Outfit::Leader => OutfitDto::Leader,
                Outfit::Dev => OutfitDto::Dev,
                Outfit::Qa => OutfitDto::Qa,
                Outfit::Designer => OutfitDto::Designer,
            },
            provider: match profile.provider {
                Provider::Claude => ProviderDto::Claude,
                Provider::Antigravity => ProviderDto::Antigravity,
            },
            reports_to: agent.reports_to().map(|id| id.0),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInput {
    name: String,
    role_title: String,
    instructions: String,
    outfit: OutfitDto,
    provider: ProviderDto,
    pub reports_to: Option<Uuid>,
}

impl From<AgentInput> for AgentProfile {
    fn from(input: AgentInput) -> Self {
        Self {
            name: input.name,
            role_title: input.role_title,
            instructions: input.instructions,
            outfit: match input.outfit {
                OutfitDto::Leader => Outfit::Leader,
                OutfitDto::Dev => Outfit::Dev,
                OutfitDto::Qa => Outfit::Qa,
                OutfitDto::Designer => Outfit::Designer,
            },
            provider: match input.provider {
                ProviderDto::Claude => Provider::Claude,
                ProviderDto::Antigravity => Provider::Antigravity,
            },
        }
    }
}
