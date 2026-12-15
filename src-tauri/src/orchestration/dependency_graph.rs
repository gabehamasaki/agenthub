use std::collections::{HashMap, HashSet};

use crate::domain::{
    project::ProjectId,
    repositories::RepositoryError,
    work_item::{WorkItemId, WorkItemStatus},
};

/// An edge says that `item` waits for `depends_on`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Dependency {
    pub item: WorkItemId,
    pub depends_on: WorkItemId,
}

pub trait DependencyRepository {
    fn dependencies_of_project(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<Dependency>, RepositoryError>;
    fn insert_dependency(&self, dependency: Dependency) -> Result<(), RepositoryError>;
    fn delete_dependency(&self, dependency: Dependency) -> Result<(), RepositoryError>;
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum DependencyError {
    #[error("a card cannot wait for itself")]
    SelfDependency,
    #[error("that dependency would make the cards wait for each other")]
    Cycle,
}

/// The cards of one project and what each waits for.
pub struct DependencyGraph {
    waits_for: HashMap<WorkItemId, Vec<WorkItemId>>,
}

impl DependencyGraph {
    pub fn new(edges: &[Dependency]) -> Self {
        let mut waits_for: HashMap<_, Vec<_>> = HashMap::new();
        for edge in edges {
            waits_for
                .entry(edge.item)
                .or_default()
                .push(edge.depends_on);
        }
        Self { waits_for }
    }

    /// Refuses the edge when `depends_on` already waits, directly or not, for `item`.
    pub fn check_new(&self, edge: Dependency) -> Result<(), DependencyError> {
        if edge.item == edge.depends_on {
            return Err(DependencyError::SelfDependency);
        }
        if self.reaches(edge.depends_on, edge.item) {
            return Err(DependencyError::Cycle);
        }
        Ok(())
    }

    fn reaches(&self, from: WorkItemId, target: WorkItemId) -> bool {
        let mut seen = HashSet::new();
        let mut pending = vec![from];
        while let Some(current) = pending.pop() {
            if current == target {
                return true;
            }
            if seen.insert(current) {
                pending.extend(self.waits_for.get(&current).into_iter().flatten());
            }
        }
        false
    }

    /// What `item` still waits for: its dependencies that are not done.
    pub fn blockers(
        &self,
        item: WorkItemId,
        statuses: &HashMap<WorkItemId, WorkItemStatus>,
    ) -> Vec<WorkItemId> {
        self.waits_for
            .get(&item)
            .into_iter()
            .flatten()
            .copied()
            .filter(|dependency| statuses.get(dependency) != Some(&WorkItemStatus::Done))
            .collect()
    }
}

/// Saves the edge unless it would close a cycle.
pub fn add_dependency(
    repository: &impl DependencyRepository,
    project_id: ProjectId,
    edge: Dependency,
) -> Result<(), AddDependencyError> {
    let graph = DependencyGraph::new(&repository.dependencies_of_project(project_id)?);
    graph.check_new(edge)?;
    repository.insert_dependency(edge)?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum AddDependencyError {
    #[error(transparent)]
    Refused(#[from] DependencyError),
    #[error(transparent)]
    Storage(#[from] RepositoryError),
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn id() -> WorkItemId {
        WorkItemId(Uuid::new_v4())
    }

    fn waits(item: WorkItemId, depends_on: WorkItemId) -> Dependency {
        Dependency { item, depends_on }
    }

    #[test]
    fn a_card_cannot_wait_for_itself() {
        let a = id();
        let graph = DependencyGraph::new(&[]);
        assert_eq!(
            graph.check_new(waits(a, a)),
            Err(DependencyError::SelfDependency)
        );
    }

    #[test]
    fn a_cycle_of_any_length_is_refused() {
        let (a, b, c) = (id(), id(), id());
        let graph = DependencyGraph::new(&[waits(a, b), waits(b, c)]);
        assert_eq!(graph.check_new(waits(c, a)), Err(DependencyError::Cycle));
        assert_eq!(graph.check_new(waits(a, c)), Ok(()));
    }

    #[test]
    fn a_diamond_is_not_a_cycle() {
        let (a, b, c, d) = (id(), id(), id(), id());
        let graph = DependencyGraph::new(&[waits(a, b), waits(a, c), waits(b, d)]);
        assert_eq!(graph.check_new(waits(c, d)), Ok(()));
    }

    #[test]
    fn only_dependencies_not_done_block() {
        let (a, b, c) = (id(), id(), id());
        let graph = DependencyGraph::new(&[waits(a, b), waits(a, c)]);
        let statuses = HashMap::from([(b, WorkItemStatus::Done), (c, WorkItemStatus::InProgress)]);
        assert_eq!(graph.blockers(a, &statuses), vec![c]);
        assert!(graph.blockers(b, &statuses).is_empty());
    }
}
