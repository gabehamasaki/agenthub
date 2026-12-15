use std::collections::HashMap;

use super::dependency_graph::DependencyGraph;
use crate::domain::work_item::{WorkItemId, WorkItemStatus};

/// Decides which cards start now. It holds no state: the runs and cards are read by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionScheduler {
    pub max_concurrent_runs: usize,
}

impl ExecutionScheduler {
    /// The `todo` cards, in the order given, that nothing blocks, as many as the free slots hold.
    pub fn next_to_start(
        &self,
        graph: &DependencyGraph,
        cards: &[(WorkItemId, WorkItemStatus)],
        active_runs: usize,
    ) -> Vec<WorkItemId> {
        let free = self.max_concurrent_runs.saturating_sub(active_runs);
        let statuses: HashMap<_, _> = cards.iter().copied().collect();
        cards
            .iter()
            .filter(|(_, status)| *status == WorkItemStatus::Todo)
            .filter(|(id, _)| graph.blockers(*id, &statuses).is_empty())
            .map(|(id, _)| *id)
            .take(free)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::orchestration::dependency_graph::Dependency;

    fn id() -> WorkItemId {
        WorkItemId(Uuid::new_v4())
    }

    #[test]
    fn a_blocked_card_waits_and_the_slots_cap_the_rest() {
        let (a, b, c, d) = (id(), id(), id(), id());
        let graph = DependencyGraph::new(&[Dependency {
            item: b,
            depends_on: a,
        }]);
        let cards = [
            (a, WorkItemStatus::Todo),
            (b, WorkItemStatus::Todo),
            (c, WorkItemStatus::Todo),
            (d, WorkItemStatus::Todo),
        ];
        let scheduler = ExecutionScheduler {
            max_concurrent_runs: 3,
        };
        assert_eq!(scheduler.next_to_start(&graph, &cards, 1), vec![a, c]);
        assert!(scheduler.next_to_start(&graph, &cards, 3).is_empty());
    }

    #[test]
    fn a_card_starts_once_its_dependency_is_done() {
        let (a, b) = (id(), id());
        let graph = DependencyGraph::new(&[Dependency {
            item: b,
            depends_on: a,
        }]);
        let cards = [(a, WorkItemStatus::Done), (b, WorkItemStatus::Todo)];
        let scheduler = ExecutionScheduler {
            max_concurrent_runs: 2,
        };
        assert_eq!(scheduler.next_to_start(&graph, &cards, 0), vec![b]);
    }
}
