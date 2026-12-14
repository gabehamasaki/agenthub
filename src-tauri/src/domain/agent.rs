use uuid::Uuid;

use super::{chat::ContextLimit, project::ProjectId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AgentId(pub Uuid);

/// The CLI that runs the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provider {
    Claude,
    Antigravity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outfit {
    Leader,
    Dev,
    Qa,
    Designer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentProfile {
    pub name: String,
    pub role_title: String,
    pub instructions: String,
    pub outfit: Outfit,
    pub provider: Provider,
    pub context_limit: ContextLimit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    id: AgentId,
    project_id: ProjectId,
    profile: AgentProfile,
    reports_to: Option<AgentId>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum AgentError {
    #[error("agent name cannot be blank")]
    BlankName,
    #[error("agent role title cannot be blank")]
    BlankRoleTitle,
    #[error("manager does not belong to the agent's project")]
    ManagerOutsideProject,
    #[error("an agent cannot report to itself or to one of its reports")]
    ReportingCycle,
}

impl AgentProfile {
    fn validated(mut self) -> Result<Self, AgentError> {
        self.name = self.name.trim().to_owned();
        self.role_title = self.role_title.trim().to_owned();
        self.instructions = self.instructions.trim().to_owned();
        if self.name.is_empty() {
            return Err(AgentError::BlankName);
        }
        if self.role_title.is_empty() {
            return Err(AgentError::BlankRoleTitle);
        }
        Ok(self)
    }
}

impl Agent {
    pub fn create(project_id: ProjectId, profile: AgentProfile) -> Result<Self, AgentError> {
        Ok(Self::restore(
            AgentId(Uuid::new_v4()),
            project_id,
            profile.validated()?,
            None,
        ))
    }

    /// Rebuilds an agent that was already validated when it was saved.
    pub fn restore(
        id: AgentId,
        project_id: ProjectId,
        profile: AgentProfile,
        reports_to: Option<AgentId>,
    ) -> Self {
        Self {
            id,
            project_id,
            profile,
            reports_to,
        }
    }

    pub fn change_profile(&mut self, profile: AgentProfile) -> Result<(), AgentError> {
        self.profile = profile.validated()?;
        Ok(())
    }

    /// `team` is every agent of the project; `None` puts the agent at the top of the org chart.
    pub fn change_manager(
        &mut self,
        manager: Option<AgentId>,
        team: &[Agent],
    ) -> Result<(), AgentError> {
        let mut next = manager;
        while let Some(id) = next {
            if id == self.id {
                return Err(AgentError::ReportingCycle);
            }
            let superior = team
                .iter()
                .find(|agent| agent.id == id && agent.project_id == self.project_id)
                .ok_or(AgentError::ManagerOutsideProject)?;
            next = superior.reports_to;
        }
        self.reports_to = manager;
        Ok(())
    }

    pub fn id(&self) -> AgentId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn profile(&self) -> &AgentProfile {
        &self.profile
    }

    pub fn reports_to(&self) -> Option<AgentId> {
        self.reports_to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str) -> AgentProfile {
        AgentProfile {
            name: name.into(),
            role_title: "Dev".into(),
            instructions: String::new(),
            outfit: Outfit::Dev,
            provider: Provider::Claude,
            context_limit: ContextLimit::new(120_000).unwrap(),
        }
    }

    fn agent(project_id: ProjectId, name: &str) -> Agent {
        Agent::create(project_id, profile(name)).unwrap()
    }

    #[test]
    fn rejects_blank_name_and_role() {
        let project_id = ProjectId(Uuid::new_v4());
        assert_eq!(
            Agent::create(project_id, profile(" ")),
            Err(AgentError::BlankName)
        );
        let without_role = AgentProfile {
            role_title: " ".into(),
            ..profile("Zeca")
        };
        assert_eq!(
            Agent::create(project_id, without_role),
            Err(AgentError::BlankRoleTitle)
        );
    }

    #[test]
    fn invalid_profile_change_keeps_the_current_profile() {
        let mut zeca = agent(ProjectId(Uuid::new_v4()), "Zeca");
        assert!(zeca.change_profile(profile("")).is_err());
        assert_eq!(zeca.profile().name, "Zeca");
    }

    #[test]
    fn sets_and_clears_the_manager() {
        let project_id = ProjectId(Uuid::new_v4());
        let lead = agent(project_id, "Lead");
        let mut dev = agent(project_id, "Dev");
        let team = [lead.clone(), dev.clone()];

        dev.change_manager(Some(lead.id()), &team).unwrap();
        assert_eq!(dev.reports_to(), Some(lead.id()));

        dev.change_manager(None, &team).unwrap();
        assert_eq!(dev.reports_to(), None);
    }

    #[test]
    fn rejects_direct_and_indirect_cycles() {
        let project_id = ProjectId(Uuid::new_v4());
        let mut lead = agent(project_id, "Lead");
        let mut dev = agent(project_id, "Dev");
        let mut qa = agent(project_id, "QA");
        dev.change_manager(Some(lead.id()), std::slice::from_ref(&lead))
            .unwrap();
        qa.change_manager(Some(dev.id()), &[lead.clone(), dev.clone()])
            .unwrap();
        let team = [lead.clone(), dev, qa.clone()];

        assert_eq!(
            lead.change_manager(Some(lead.id()), &team),
            Err(AgentError::ReportingCycle)
        );
        assert_eq!(
            lead.change_manager(Some(qa.id()), &team),
            Err(AgentError::ReportingCycle)
        );
        assert_eq!(lead.reports_to(), None);
    }

    #[test]
    fn rejects_manager_from_another_project() {
        let outsider = agent(ProjectId(Uuid::new_v4()), "Outsider");
        let mut dev = agent(ProjectId(Uuid::new_v4()), "Dev");
        assert_eq!(
            dev.change_manager(Some(outsider.id()), &[outsider]),
            Err(AgentError::ManagerOutsideProject)
        );
    }
}
