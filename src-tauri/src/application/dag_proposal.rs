use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::work_items::{WorkItemDraft, WorkItemsError, create_work_item},
    domain::{
        agent::AgentId,
        project::ProjectId,
        repositories::{AgentRepository, ProjectRepository, RepositoryError, WorkItemRepository},
        work_item::{WorkItem, WorkItemId, WorkItemKind},
    },
    orchestration::{
        dependency_graph::{Dependency, DependencyGraph, DependencyRepository},
        workflow_engine::{AutonomyMode, WorkflowSettings},
    },
};

const KINDS: [&str; 4] = ["epic", "story", "task", "bug"];

/// One card of the proposed graph. `key` is how the other nodes name it before it has a number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DagNode {
    pub key: String,
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub assignee_id: Option<Uuid>,
    /// Keys of the nodes that must be done first.
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// An `AutonomyMode` key; `supervised` when absent.
    #[serde(default)]
    pub autonomy: Option<String>,
}

/// The cards the CEO wants on the board, waiting for the user to approve or edit them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagProposal {
    pub nodes: Vec<DagNode>,
}

#[derive(Debug, thiserror::Error)]
pub enum DagError {
    #[error("the proposal has no cards")]
    Empty,
    #[error("every card needs a key and a title")]
    BlankKeyOrTitle,
    #[error("two cards use the key \"{0}\"")]
    DuplicateKey(String),
    #[error("\"{0}\" is not a kind of card the graph can hold (use epic, story, task or bug)")]
    UnknownKind(String),
    #[error("\"{from}\" waits for \"{missing}\", which is not in the proposal")]
    UnknownDependency { from: String, missing: String },
    #[error("\"{0}\" is not an autonomy mode (ask, plan, supervised or autonomous)")]
    UnknownAutonomy(String),
    #[error("the cards wait for each other in a cycle through \"{0}\"")]
    Cycle(String),
    #[error(transparent)]
    Card(#[from] WorkItemsError),
    #[error(transparent)]
    Storage(#[from] RepositoryError),
}

/// The one open proposal of each project.
pub trait DagProposalRepository {
    /// Replaces the open proposal; `None` closes it.
    fn save_dag_proposal(
        &self,
        project_id: ProjectId,
        proposal: Option<&DagProposal>,
    ) -> Result<(), RepositoryError>;
    fn dag_proposal_of(
        &self,
        project_id: ProjectId,
    ) -> Result<Option<DagProposal>, RepositoryError>;
}

impl DagProposal {
    pub fn validate(&self) -> Result<(), DagError> {
        if self.nodes.is_empty() {
            return Err(DagError::Empty);
        }
        let mut ids: HashMap<&str, WorkItemId> = HashMap::new();
        for node in &self.nodes {
            if node.key.trim().is_empty() || node.title.trim().is_empty() {
                return Err(DagError::BlankKeyOrTitle);
            }
            if !KINDS.contains(&node.kind.as_str()) {
                return Err(DagError::UnknownKind(node.kind.clone()));
            }
            if let Some(key) = node.autonomy.as_deref()
                && AutonomyMode::from_key(key).is_none()
            {
                return Err(DagError::UnknownAutonomy(key.to_owned()));
            }
            if ids.insert(&node.key, WorkItemId(Uuid::new_v4())).is_some() {
                return Err(DagError::DuplicateKey(node.key.clone()));
            }
        }
        let mut edges = Vec::new();
        for node in &self.nodes {
            for missing in &node.depends_on {
                let Some(&depends_on) = ids.get(missing.as_str()) else {
                    return Err(DagError::UnknownDependency {
                        from: node.key.clone(),
                        missing: missing.clone(),
                    });
                };
                let edge = Dependency {
                    item: ids[node.key.as_str()],
                    depends_on,
                };
                DependencyGraph::new(&edges)
                    .check_new(edge)
                    .map_err(|_| DagError::Cycle(node.key.clone()))?;
                edges.push(edge);
            }
        }
        Ok(())
    }
}

/// Creates the cards, the "waits for" edges and the autonomy of each, and closes the open
/// proposal. Nothing is created when the graph is invalid. `playbook_id` marks the cards of a
/// playbook run.
pub fn approve_dag<S>(
    store: &S,
    project_id: ProjectId,
    reporter_id: Option<AgentId>,
    proposal: &DagProposal,
    playbook_id: Option<&str>,
) -> Result<Vec<WorkItem>, DagError>
where
    S: ProjectRepository
        + AgentRepository
        + WorkItemRepository
        + DependencyRepository
        + WorkflowSettings
        + DagProposalRepository,
{
    proposal.validate()?;
    let mut created: HashMap<&str, WorkItem> = HashMap::new();
    for node in &proposal.nodes {
        let item = create_work_item(
            store,
            project_id,
            reporter_id,
            WorkItemDraft {
                kind: kind_of(&node.kind),
                title: node.title.clone(),
                description: node.description.clone(),
                parent_id: None,
                assignee_id: node.assignee_id.map(AgentId),
            },
        )?;
        let mode = node
            .autonomy
            .as_deref()
            .and_then(AutonomyMode::from_key)
            .unwrap_or(AutonomyMode::Supervised);
        store.set_autonomy(item.id(), mode)?;
        if let Some(playbook_id) = playbook_id {
            store.set_playbook_id(item.id(), playbook_id)?;
        }
        created.insert(&node.key, item);
    }
    for node in &proposal.nodes {
        for depends_on in &node.depends_on {
            store.insert_dependency(Dependency {
                item: created[node.key.as_str()].id(),
                depends_on: created[depends_on.as_str()].id(),
            })?;
        }
    }
    store.save_dag_proposal(project_id, None)?;
    Ok(proposal
        .nodes
        .iter()
        .map(|node| {
            created
                .remove(node.key.as_str())
                .expect("every node was created")
        })
        .collect())
}

fn kind_of(key: &str) -> WorkItemKind {
    match key {
        "epic" => WorkItemKind::Epic,
        "story" => WorkItemKind::Story,
        "bug" => WorkItemKind::Bug,
        _ => WorkItemKind::Task,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(key: &str, depends_on: &[&str]) -> DagNode {
        DagNode {
            key: key.into(),
            kind: "task".into(),
            title: key.into(),
            description: String::new(),
            assignee_id: None,
            depends_on: depends_on.iter().map(|key| (*key).to_owned()).collect(),
            autonomy: None,
        }
    }

    fn proposal(nodes: Vec<DagNode>) -> DagProposal {
        DagProposal { nodes }
    }

    #[test]
    fn a_graph_in_order_is_valid() {
        let graph = proposal(vec![
            node("a", &[]),
            node("b", &["a"]),
            node("c", &["a", "b"]),
        ]);
        assert!(graph.validate().is_ok());
    }

    #[test]
    fn each_mistake_is_named() {
        assert!(matches!(proposal(vec![]).validate(), Err(DagError::Empty)));
        assert!(matches!(
            proposal(vec![node("a", &[]), node("a", &[])]).validate(),
            Err(DagError::DuplicateKey(_))
        ));
        assert!(matches!(
            proposal(vec![node("a", &["z"])]).validate(),
            Err(DagError::UnknownDependency { .. })
        ));
        assert!(matches!(
            proposal(vec![node("a", &["b"]), node("b", &["a"])]).validate(),
            Err(DagError::Cycle(_))
        ));
        assert!(matches!(
            proposal(vec![node("a", &["a"])]).validate(),
            Err(DagError::Cycle(_))
        ));
        let mut subtask = node("a", &[]);
        subtask.kind = "subtask".into();
        assert!(matches!(
            proposal(vec![subtask]).validate(),
            Err(DagError::UnknownKind(_))
        ));
        let mut odd = node("a", &[]);
        odd.autonomy = Some("reckless".into());
        assert!(matches!(
            proposal(vec![odd]).validate(),
            Err(DagError::UnknownAutonomy(_))
        ));
    }
}
