use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::team::TeamId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    team_id: TeamId,
    name: String,
    path: PathBuf,
    /// `None` until the CEO or the user describes the project.
    brief: Option<ProjectBrief>,
    permissions: Permissions,
    /// The most a cycle may cost, estimated, in millionths of a dollar. `None`: no limit.
    cycle_cost_cap_micros: Option<u64>,
    /// Whether the agents wait for the plan's usage limit to reset and go on by themselves.
    resumes_after_limit: bool,
    /// Whether the CEO reports on the board to the user from time to time.
    ceo_updates: bool,
    /// Share of the context limit at which an idle agent swaps its chat for a note. 0: never.
    idle_renewal_percent: u8,
}

/// What the agents of a project may do without asking the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permissions {
    /// Every tool call asks.
    Ask,
    /// Commands and files inside the project's folder go ahead; anything that reaches outside it
    /// asks. New projects start here, since asking stalls the work the user left running.
    InsideProject,
    /// The user trusts whoever works here: nobody asks.
    Everything,
}

/// What the project is. The team and the way it works follow from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectBrief {
    kind: String,
    scope: String,
    tags: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BriefError {
    #[error("the kind of project cannot be blank")]
    BlankKind,
}

impl ProjectBrief {
    /// Tags are written in lowercase, without repeating.
    pub fn new(kind: &str, scope: &str, tags: &[String]) -> Result<Self, BriefError> {
        let kind = kind.trim();
        if kind.is_empty() {
            return Err(BriefError::BlankKind);
        }
        let mut unique: Vec<String> = Vec::new();
        for tag in tags.iter().map(|tag| tag.trim().to_lowercase()) {
            if !tag.is_empty() && !unique.contains(&tag) {
                unique.push(tag);
            }
        }
        Ok(Self {
            kind: kind.to_owned(),
            scope: scope.trim().to_owned(),
            tags: unique,
        })
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }

    pub fn tags(&self) -> &[String] {
        &self.tags
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProjectError {
    #[error("project name cannot be blank")]
    BlankName,
    #[error("project path must be absolute")]
    RelativePath,
}

impl Project {
    pub const DEFAULT_IDLE_RENEWAL_PERCENT: u8 = 25;

    pub fn create(name: &str, path: PathBuf, team_id: TeamId) -> Result<Self, ProjectError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ProjectError::BlankName);
        }
        if !path.is_absolute() {
            return Err(ProjectError::RelativePath);
        }
        Ok(Self::restore(
            ProjectId(Uuid::new_v4()),
            team_id,
            name.to_owned(),
            path,
            None,
            Permissions::InsideProject,
        ))
    }

    /// Rebuilds a project that was already validated when it was created.
    pub fn restore(
        id: ProjectId,
        team_id: TeamId,
        name: String,
        path: PathBuf,
        brief: Option<ProjectBrief>,
        permissions: Permissions,
    ) -> Self {
        Self {
            id,
            team_id,
            name,
            path,
            brief,
            permissions,
            cycle_cost_cap_micros: None,
            resumes_after_limit: true,
            ceo_updates: true,
            idle_renewal_percent: Self::DEFAULT_IDLE_RENEWAL_PERCENT,
        }
    }

    #[must_use]
    pub fn with_cycle_cost_cap(mut self, micros: Option<u64>) -> Self {
        self.cycle_cost_cap_micros = micros;
        self
    }

    pub fn set_cycle_cost_cap(&mut self, micros: Option<u64>) {
        self.cycle_cost_cap_micros = micros.filter(|micros| *micros > 0);
    }

    #[must_use]
    pub fn with_resumes_after_limit(mut self, resumes: bool) -> Self {
        self.resumes_after_limit = resumes;
        self
    }

    pub fn set_resumes_after_limit(&mut self, resumes: bool) {
        self.resumes_after_limit = resumes;
    }

    #[must_use]
    pub fn with_ceo_updates(mut self, on: bool) -> Self {
        self.ceo_updates = on;
        self
    }

    pub fn set_ceo_updates(&mut self, on: bool) {
        self.ceo_updates = on;
    }

    #[must_use]
    pub fn with_idle_renewal_percent(mut self, percent: u8) -> Self {
        self.idle_renewal_percent = percent.min(100);
        self
    }

    pub fn set_idle_renewal_percent(&mut self, percent: u8) {
        self.idle_renewal_percent = percent.min(100);
    }

    pub fn idle_renewal_percent(&self) -> u8 {
        self.idle_renewal_percent
    }

    pub fn ceo_updates(&self) -> bool {
        self.ceo_updates
    }

    pub fn resumes_after_limit(&self) -> bool {
        self.resumes_after_limit
    }

    pub fn cycle_cost_cap(&self) -> Option<u64> {
        self.cycle_cost_cap_micros
    }

    pub fn assign_team(&mut self, team_id: TeamId) {
        self.team_id = team_id;
    }

    pub fn describe(&mut self, brief: ProjectBrief) {
        self.brief = Some(brief);
    }

    pub fn set_permissions(&mut self, permissions: Permissions) {
        self.permissions = permissions;
    }

    pub fn permissions(&self) -> Permissions {
        self.permissions
    }

    pub fn brief(&self) -> Option<&ProjectBrief> {
        self.brief.as_ref()
    }

    pub fn id(&self) -> ProjectId {
        self.id
    }

    pub fn team_id(&self) -> TeamId {
        self.team_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create(name: &str, path: &str) -> Result<Project, ProjectError> {
        Project::create(name, path.into(), TeamId(Uuid::new_v4()))
    }

    #[test]
    fn trims_the_name() {
        let path = std::env::temp_dir().join("agenthub");
        let project = create("  AgentHub ", path.to_str().unwrap()).unwrap();
        assert_eq!(project.name(), "AgentHub");
    }

    #[test]
    fn a_brief_needs_a_kind_and_keeps_each_tag_once() {
        let tags = ["Pixel Art".to_owned(), " pixel art ".into(), " ".into()];
        let brief = ProjectBrief::new(" Jogo ", "", &tags).unwrap();
        assert_eq!(brief.kind(), "Jogo");
        assert_eq!(brief.tags(), ["pixel art"]);
        assert_eq!(
            ProjectBrief::new(" ", "x", &tags),
            Err(BriefError::BlankKind)
        );
    }

    #[test]
    fn a_new_project_stays_inside_its_folder() {
        let path = std::env::temp_dir().join("agenthub");
        let project = create("AgentHub", path.to_str().unwrap()).unwrap();
        assert_eq!(project.permissions(), Permissions::InsideProject);
    }

    #[test]
    fn rejects_blank_name_and_relative_path() {
        assert_eq!(create("  ", "/work"), Err(ProjectError::BlankName));
        assert_eq!(create("AgentHub", "work"), Err(ProjectError::RelativePath));
    }
}
