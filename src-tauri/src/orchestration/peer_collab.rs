//! Agents asking each other, without going through the director: the limits that keep it from
//! looping or spending without end, and the rules of the help that needs a worktree.

use super::workflow_engine::{AutonomyMode, WorkRun};
use crate::domain::{
    agent::{Agent, AgentId},
    repositories::RepositoryError,
    task::TaskId,
};

/// How many agents deep a question may pass on: A asks B, B asks C, and no further.
pub const MAX_HOP_DEPTH: usize = 2;
/// What one task may ask of its colleagues, so a curious agent does not open sessions without end.
pub const MAX_PEER_CALLS_PER_TASK: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PeerError {
    #[error("you cannot ask yourself")]
    AskingSelf,
    #[error("{0} is already in this chain of questions, so asking them again would go in circles")]
    CycleDetected(String),
    #[error(
        "this question already passed through {MAX_HOP_DEPTH} people: answer with what you know"
    )]
    TooDeep,
    #[error(
        "you already asked {MAX_PEER_CALLS_PER_TASK} questions in this task: decide with what you have"
    )]
    TooManyCalls,
    #[error("helping a colleague needs a worktree, and this work has none")]
    NoWorktree,
    #[error("say what you ask in question")]
    BlankQuestion,
}

/// Who asked whom to answer the question in hand, the first asker first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallChain(Vec<AgentId>);

impl CallChain {
    pub fn started_by(asker: AgentId) -> Self {
        Self(vec![asker])
    }

    /// The chain after `peer` is asked, or why that is not allowed.
    pub fn ask(&self, peer: &Agent) -> Result<Self, PeerError> {
        if self.0.last() == Some(&peer.id()) {
            return Err(PeerError::AskingSelf);
        }
        if self.0.contains(&peer.id()) {
            return Err(PeerError::CycleDetected(peer.profile().name.clone()));
        }
        // The first asker is not a hop: depth counts the people asked.
        if self.0.len() > MAX_HOP_DEPTH {
            return Err(PeerError::TooDeep);
        }
        let mut chain = self.0.clone();
        chain.push(peer.id());
        Ok(Self(chain))
    }
}

/// Whether the task may ask one more question, given the ones it already asked.
pub fn check_budget(calls_so_far: usize) -> Result<(), PeerError> {
    match calls_so_far >= MAX_PEER_CALLS_PER_TASK {
        true => Err(PeerError::TooManyCalls),
        false => Ok(()),
    }
}

/// Who is in the team, for whoever wants to ask: name, role and area, nothing else.
pub fn team_directory(team: &[Agent], asker: AgentId) -> String {
    let others: Vec<String> = team
        .iter()
        .filter(|member| member.id() != asker)
        .map(|member| {
            let profile = member.profile();
            match &profile.area {
                Some(area) => format!("{} ({}, {area})", profile.name, profile.role_title),
                None => format!("{} ({})", profile.name, profile.role_title),
            }
        })
        .collect();
    if others.is_empty() {
        return String::new();
    }
    format!(
        "Colegas a quem você pode perguntar com `ask_peer`: {}.",
        others.join("; ")
    )
}

/// What a handoff does first, by how much the card is trusted to run on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandoffStep {
    /// The owner approves quickly before anyone else writes in the worktree.
    AskApproval,
    /// Saves a checkpoint of the worktree, then the colleague writes.
    CheckpointFirst,
}

/// Helping inside the same run writes in its worktree, so without one there is nothing to share.
pub fn plan_handoff(run: Option<&WorkRun>, mode: AutonomyMode) -> Result<HandoffStep, PeerError> {
    let has_worktree = run.is_some_and(|run| run.worktree_path.is_some());
    if !has_worktree || mode == AutonomyMode::Ask {
        return Err(PeerError::NoWorktree);
    }
    Ok(match mode {
        AutonomyMode::Autonomous => HandoffStep::CheckpointFirst,
        _ => HandoffStep::AskApproval,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerInteraction {
    /// `None` when the question came from a task with no run, as in `Ask` mode.
    pub run_id: Option<uuid::Uuid>,
    pub task_id: Option<TaskId>,
    pub from: AgentId,
    pub to: AgentId,
    pub question: String,
    pub answer: String,
}

pub trait PeerRepository {
    fn record_peer_interaction(&self, interaction: &PeerInteraction)
    -> Result<(), RepositoryError>;
    /// How many questions the task already asked.
    fn peer_calls_of_task(&self, task_id: TaskId) -> Result<usize, RepositoryError>;
    fn peer_interactions_of_task(
        &self,
        task_id: TaskId,
    ) -> Result<Vec<PeerInteraction>, RepositoryError>;
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::{
        domain::{agent::AgentProfile, project::ProjectId, work_item::WorkItemId},
        orchestration::workflow_engine::RunStatus,
    };

    fn agent(name: &str) -> Agent {
        Agent::create(
            crate::domain::team::TeamId(uuid::Uuid::new_v4()),
            AgentProfile {
                name: name.into(),
                role_title: "Dev".into(),
                area: Some("Engenharia".into()),
                gender: None,
                instructions: String::new(),
                outfit: None,
                provider: crate::domain::agent::Provider::Claude,
                model: None,
                voice: None,
            },
        )
        .unwrap()
    }

    fn run(worktree: Option<&str>) -> WorkRun {
        WorkRun {
            id: uuid::Uuid::new_v4(),
            project_id: ProjectId(uuid::Uuid::new_v4()),
            work_item_id: WorkItemId(uuid::Uuid::new_v4()),
            agent_id: AgentId(uuid::Uuid::new_v4()),
            variant_label: None,
            branch_name: None,
            base_commit: None,
            worktree_path: worktree.map(PathBuf::from),
            status: RunStatus::Running,
            fix_attempts: 0,
        }
    }

    #[test]
    fn nobody_asks_themselves_or_someone_already_in_the_chain() {
        let (a, b) = (agent("A"), agent("B"));
        let chain = CallChain::started_by(a.id());
        assert_eq!(chain.ask(&a), Err(PeerError::AskingSelf));
        let chain = chain.ask(&b).unwrap();
        assert_eq!(chain.ask(&a), Err(PeerError::CycleDetected("A".into())));
    }

    #[test]
    fn a_question_passes_through_at_most_two_people() {
        let (a, b, c, d) = (agent("A"), agent("B"), agent("C"), agent("D"));
        let chain = CallChain::started_by(a.id())
            .ask(&b)
            .unwrap()
            .ask(&c)
            .unwrap();
        assert_eq!(chain.ask(&d), Err(PeerError::TooDeep));
    }

    #[test]
    fn a_task_asks_four_questions_and_no_more() {
        assert_eq!(check_budget(3), Ok(()));
        assert_eq!(check_budget(4), Err(PeerError::TooManyCalls));
    }

    #[test]
    fn the_directory_lists_everyone_but_the_asker() {
        let (a, b) = (agent("Ana"), agent("Bia"));
        let directory = team_directory(&[a.clone(), b], a.id());
        assert!(directory.contains("Bia (Dev, Engenharia)"));
        assert!(!directory.contains("Ana"));
        assert_eq!(team_directory(std::slice::from_ref(&a), a.id()), "");
    }

    #[test]
    fn a_handoff_needs_a_worktree_and_waits_for_approval_unless_autonomous() {
        let with = run(Some("/work/tree"));
        assert_eq!(
            plan_handoff(None, AutonomyMode::Autonomous),
            Err(PeerError::NoWorktree)
        );
        assert_eq!(
            plan_handoff(Some(&run(None)), AutonomyMode::Plan),
            Err(PeerError::NoWorktree)
        );
        assert_eq!(
            plan_handoff(Some(&with), AutonomyMode::Ask),
            Err(PeerError::NoWorktree)
        );
        assert_eq!(
            plan_handoff(Some(&with), AutonomyMode::Plan),
            Ok(HandoffStep::AskApproval)
        );
        assert_eq!(
            plan_handoff(Some(&with), AutonomyMode::Supervised),
            Ok(HandoffStep::AskApproval)
        );
        assert_eq!(
            plan_handoff(Some(&with), AutonomyMode::Autonomous),
            Ok(HandoffStep::CheckpointFirst)
        );
    }
}
