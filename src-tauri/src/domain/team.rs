use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TeamId(pub Uuid);

/// A group of agents and their org chart, which can work on several projects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    id: TeamId,
    name: String,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TeamError {
    #[error("team name cannot be blank")]
    BlankName,
}

impl Team {
    pub fn create(name: &str) -> Result<Self, TeamError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(TeamError::BlankName);
        }
        Ok(Self::restore(TeamId(Uuid::new_v4()), name.to_owned()))
    }

    /// Rebuilds a team that was already validated when it was created.
    pub fn restore(id: TeamId, name: String) -> Self {
        Self { id, name }
    }

    pub fn id(&self) -> TeamId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
