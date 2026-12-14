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
