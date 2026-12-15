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
    /// The user trusts whoever works here: nobody asks for permission.
    /// New projects start trusted, since asking stalls the work the user left running.
    allows_everything: bool,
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
            true,
        ))
    }

    /// Rebuilds a project that was already validated when it was created.
    pub fn restore(
        id: ProjectId,
        team_id: TeamId,
        name: String,
        path: PathBuf,
        brief: Option<ProjectBrief>,
        allows_everything: bool,
    ) -> Self {
        Self {
            id,
            team_id,
            name,
            path,
            brief,
            allows_everything,
        }
    }

    pub fn assign_team(&mut self, team_id: TeamId) {
        self.team_id = team_id;
    }

    pub fn describe(&mut self, brief: ProjectBrief) {
        self.brief = Some(brief);
    }

    pub fn allow_everything(&mut self, allows: bool) {
        self.allows_everything = allows;
    }

    pub fn allows_everything(&self) -> bool {
        self.allows_everything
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
    fn a_new_project_allows_everything() {
        let path = std::env::temp_dir().join("agenthub");
        let project = create("AgentHub", path.to_str().unwrap()).unwrap();
        assert!(project.allows_everything());
    }

    #[test]
    fn rejects_blank_name_and_relative_path() {
        assert_eq!(create("  ", "/work"), Err(ProjectError::BlankName));
        assert_eq!(create("AgentHub", "work"), Err(ProjectError::RelativePath));
    }
}
