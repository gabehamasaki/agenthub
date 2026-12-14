use super::{
    agent::{Agent, AgentId},
    project::{Project, ProjectId},
};

/// An agent's place in a project. The same agent has separate tasks, chat and notes in each one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seat {
    pub project_id: ProjectId,
    pub agent_id: AgentId,
}

impl Seat {
    pub fn of(agent: &Agent, project: &Project) -> Self {
        Self {
            project_id: project.id(),
            agent_id: agent.id(),
        }
    }
}
