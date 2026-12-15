use uuid::Uuid;

use super::{gender::Gender, outfit::Outfit, project::Project, team::TeamId, voice::Voice};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AgentId(pub Uuid);

/// The CLI that runs the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provider {
    Claude,
    Antigravity,
}

/// Ids given by the CLI, which is the only one to know which of them exist today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelChoice {
    pub model: String,
    /// Each model has its own levels; `None` uses the model's default one.
    pub effort: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentProfile {
    pub name: String,
    pub role_title: String,
    /// The part of the team the agent works in, such as "Engenharia". `None` outside any area.
    pub area: Option<String>,
    pub instructions: String,
    /// `None` gives the agent the costume of its name, or one picked from its id.
    pub outfit: Option<Outfit>,
    pub provider: Provider,
    /// `None` uses the model that the CLI is set to.
    pub model: Option<ModelChoice>,
    /// `None` gives the agent a voice of its own, picked from its id.
    pub voice: Option<Voice>,
    /// Set at hire from the name. `None` only before the first save, and for agents that existed
    /// before the field did, who get it guessed from the name.
    pub gender: Option<Gender>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    id: AgentId,
    /// `None` for the CEO, who belongs to the company and works on every project.
    team_id: Option<TeamId>,
    profile: AgentProfile,
    reports_to: Option<AgentId>,
}

const CEO_ROLE: &str = "CEO";

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum AgentError {
    #[error("agent name cannot be blank")]
    BlankName,
    #[error("agent role title cannot be blank")]
    BlankRoleTitle,
    #[error("manager does not belong to the agent's team")]
    ManagerOutsideTeam,
    #[error("an agent cannot report to itself or to one of its reports")]
    ReportingCycle,
}

impl AgentProfile {
    fn validated(mut self) -> Result<Self, AgentError> {
        self.name = self.name.trim().to_owned();
        self.role_title = self.role_title.trim().to_owned();
        self.instructions = self.instructions.trim().to_owned();
        self.area = self
            .area
            .map(|area| area.trim().to_owned())
            .filter(|area| !area.is_empty());
        if self.name.is_empty() {
            return Err(AgentError::BlankName);
        }
        if self.role_title.is_empty() {
            return Err(AgentError::BlankRoleTitle);
        }
        self.gender
            .get_or_insert_with(|| Gender::guess_from_name(&self.name));
        Ok(self)
    }
}

impl Agent {
    pub fn create(team_id: TeamId, profile: AgentProfile) -> Result<Self, AgentError> {
        Ok(Self::restore(
            AgentId(Uuid::new_v4()),
            Some(team_id),
            profile.validated()?,
            None,
        ))
    }

    pub fn ceo(
        name: String,
        provider: Provider,
        model: Option<ModelChoice>,
    ) -> Result<Self, AgentError> {
        let profile = AgentProfile {
            name,
            role_title: CEO_ROLE.into(),
            area: None,
            instructions: String::new(),
            outfit: None,
            provider,
            model,
            voice: None,
            gender: None,
        };
        Ok(Self::restore(
            AgentId(Uuid::new_v4()),
            None,
            profile.validated()?,
            None,
        ))
    }

    /// Rebuilds an agent that was already validated when it was saved.
    pub fn restore(
        id: AgentId,
        team_id: Option<TeamId>,
        profile: AgentProfile,
        reports_to: Option<AgentId>,
    ) -> Self {
        Self {
            id,
            team_id,
            profile,
            reports_to,
        }
    }

    pub fn gender(&self) -> Gender {
        self.profile
            .gender
            .unwrap_or_else(|| Gender::guess_from_name(&self.profile.name))
    }

    pub fn outfit(&self) -> Outfit {
        let picked = Outfit::picked_for(&self.profile.name, self.id.0, self.gender());
        self.profile.outfit.unwrap_or(picked)
    }

    pub fn voice(&self) -> Voice {
        let picked = Voice::picked_for(self.gender(), self.id.0.as_bytes()[0]);
        self.profile.voice.unwrap_or(picked)
    }

    /// The CEO may change everything but the role.
    pub fn change_profile(&mut self, mut profile: AgentProfile) -> Result<(), AgentError> {
        if self.is_ceo() {
            profile.role_title = CEO_ROLE.into();
        }
        self.profile = profile.validated()?;
        Ok(())
    }

    /// `team` is every agent of the team; `None` puts the agent at the top of the org chart.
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
                .find(|agent| agent.id == id && agent.team_id == self.team_id)
                .ok_or(AgentError::ManagerOutsideTeam)?;
            next = superior.reports_to;
        }
        self.reports_to = manager;
        Ok(())
    }

    pub fn id(&self) -> AgentId {
        self.id
    }

    pub fn team_id(&self) -> Option<TeamId> {
        self.team_id
    }

    pub fn is_ceo(&self) -> bool {
        self.team_id.is_none()
    }

    pub fn works_on(&self, project: &Project) -> bool {
        self.team_id
            .is_none_or(|team_id| team_id == project.team_id())
    }

    /// Whoever has no manager in the team answers to the CEO.
    pub fn answers_to(&self, superior: &Agent) -> bool {
        match self.reports_to {
            Some(manager) => manager == superior.id,
            None => superior.is_ceo() && !self.is_ceo(),
        }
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
            area: None,
            instructions: String::new(),
            outfit: None,
            provider: Provider::Claude,
            model: None,
            voice: None,
            gender: None,
        }
    }

    fn agent(team_id: TeamId, name: &str) -> Agent {
        Agent::create(team_id, profile(name)).unwrap()
    }

    #[test]
    fn rejects_blank_name_and_role() {
        let team_id = TeamId(Uuid::new_v4());
        assert_eq!(
            Agent::create(team_id, profile(" ")),
            Err(AgentError::BlankName)
        );
        let without_role = AgentProfile {
            role_title: " ".into(),
            ..profile("Zeca")
        };
        assert_eq!(
            Agent::create(team_id, without_role),
            Err(AgentError::BlankRoleTitle)
        );
    }

    #[test]
    fn invalid_profile_change_keeps_the_current_profile() {
        let mut zeca = agent(TeamId(Uuid::new_v4()), "Zeca");
        assert!(zeca.change_profile(profile("")).is_err());
        assert_eq!(zeca.profile().name, "Zeca");
    }

    #[test]
    fn sets_and_clears_the_manager() {
        let team_id = TeamId(Uuid::new_v4());
        let lead = agent(team_id, "Lead");
        let mut dev = agent(team_id, "Dev");
        let team = [lead.clone(), dev.clone()];

        dev.change_manager(Some(lead.id()), &team).unwrap();
        assert_eq!(dev.reports_to(), Some(lead.id()));

        dev.change_manager(None, &team).unwrap();
        assert_eq!(dev.reports_to(), None);
    }

    #[test]
    fn the_ceo_keeps_the_role_and_reports_to_nobody() {
        let mut ceo = Agent::ceo("Cacau".into(), Provider::Claude, None).unwrap();
        ceo.change_profile(profile("Bento")).unwrap();
        assert_eq!(
            (&*ceo.profile().name, &*ceo.profile().role_title),
            ("Bento", "CEO")
        );
        let dev = agent(TeamId(Uuid::new_v4()), "Dev");
        assert_eq!(
            ceo.change_manager(Some(dev.id()), &[dev]),
            Err(AgentError::ManagerOutsideTeam)
        );
    }

    #[test]
    fn rejects_direct_and_indirect_cycles() {
        let team_id = TeamId(Uuid::new_v4());
        let mut lead = agent(team_id, "Lead");
        let mut dev = agent(team_id, "Dev");
        let mut qa = agent(team_id, "QA");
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
    fn rejects_manager_from_another_team() {
        let outsider = agent(TeamId(Uuid::new_v4()), "Outsider");
        let mut dev = agent(TeamId(Uuid::new_v4()), "Dev");
        assert_eq!(
            dev.change_manager(Some(outsider.id()), &[outsider]),
            Err(AgentError::ManagerOutsideTeam)
        );
    }

    #[test]
    fn gender_follows_the_name_at_hire_and_the_look_and_voice_follow_it() {
        let team = TeamId(Uuid::new_v4());
        for _ in 0..50 {
            let woman = agent(team, "Mariana");
            assert_eq!(woman.profile().gender, Some(Gender::Female));
            assert_eq!(woman.outfit().gender(), Gender::Female);
            assert_eq!(woman.voice().gender(), Gender::Female);
            let man = agent(team, "Rafael");
            assert_eq!(man.outfit().gender(), Gender::Male);
            assert_eq!(man.voice().gender(), Gender::Male);
        }
    }

    #[test]
    fn a_chosen_gender_wins_over_the_name() {
        let mut zeca = agent(TeamId(Uuid::new_v4()), "Zeca");
        let male = AgentProfile {
            gender: Some(Gender::Male),
            ..profile("Zeca")
        };
        zeca.change_profile(male).unwrap();
        assert_eq!(zeca.gender(), Gender::Male);
        assert_eq!(zeca.voice().gender(), Gender::Male);
    }

    #[test]
    fn each_agent_keeps_a_voice_until_one_is_chosen() {
        let team = TeamId(Uuid::new_v4());
        let voices: Vec<_> = (0..400)
            .flat_map(|_| ["Zeca", "Zeco"])
            .map(|name| Agent::create(team, profile(name)).unwrap().voice())
            .collect();
        assert!(Voice::ALL.iter().all(|voice| voices.contains(voice)));

        let mut agent = Agent::create(team, profile("Zeca")).unwrap();
        assert_eq!(agent.voice(), agent.clone().voice());
        let chosen = AgentProfile {
            voice: Some(Voice::JeffLow),
            ..profile("Zeca")
        };
        agent.change_profile(chosen).unwrap();
        assert_eq!(agent.voice(), Voice::JeffLow);
    }

    #[test]
    fn a_blank_area_means_no_area() {
        let team_id = TeamId(Uuid::new_v4());
        let blank = AgentProfile {
            area: Some("  ".into()),
            ..profile("Zeca")
        };
        let named = AgentProfile {
            area: Some(" Engenharia ".into()),
            ..profile("Zeca")
        };
        assert_eq!(Agent::create(team_id, blank).unwrap().profile().area, None);
        assert_eq!(
            Agent::create(team_id, named)
                .unwrap()
                .profile()
                .area
                .as_deref(),
            Some("Engenharia")
        );
    }
}
