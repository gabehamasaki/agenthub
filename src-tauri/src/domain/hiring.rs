use super::agent::AgentProfile;

/// Someone who is not hired yet. `key` tells the members of one list apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMember {
    pub key: String,
    pub profile: AgentProfile,
    /// Key of another member of the list, or id of someone already in the team.
    pub manager: Option<String>,
}

/// Someone the CEO suggests for a team, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub member: NewMember,
    pub reason: String,
}

/// What the CEO wants to hire for a project, waiting for the user. Empty when there is none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Proposal {
    /// A team to create for the project, which then leaves its current team. `None` hires into
    /// the current team.
    pub new_team: Option<String>,
    pub candidates: Vec<Candidate>,
}
