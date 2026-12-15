use std::{
    collections::HashMap,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
};

use tokio::sync::oneshot;

use crate::domain::seat::Seat;

/// What an agent shows the owner to get a yes or a no: a design, a briefing, a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequest {
    pub id: u64,
    pub seat: Seat,
    pub title: String,
    /// Markdown.
    pub description: String,
    /// Absolute paths of the images and files to look at.
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalAnswer {
    pub approved: bool,
    /// What the owner typed along with the answer. Can be empty.
    pub comment: String,
}

/// The requests that wait for the owner. The agent that asked waits too, until it is answered.
#[derive(Default)]
pub struct Approvals {
    next_id: AtomicU64,
    waiting: Mutex<HashMap<u64, (ApprovalRequest, oneshot::Sender<ApprovalAnswer>)>>,
}

impl Approvals {
    /// Registers the request and gives the receiver where the answer will arrive.
    pub fn open(
        &self,
        seat: Seat,
        title: String,
        description: String,
        files: Vec<String>,
    ) -> (ApprovalRequest, oneshot::Receiver<ApprovalAnswer>) {
        let request = ApprovalRequest {
            id: self.next_id.fetch_add(1, Ordering::Relaxed) + 1,
            seat,
            title,
            description,
            files,
        };
        let (reply, answer) = oneshot::channel();
        self.waiting().insert(request.id, (request.clone(), reply));
        (request, answer)
    }

    /// `false` when it was already answered, or its agent gave up.
    pub fn answer(&self, id: u64, answer: ApprovalAnswer) -> bool {
        let Some((_, reply)) = self.waiting().remove(&id) else {
            return false;
        };
        reply.send(answer).is_ok()
    }

    /// Takes a request out without an answer: its agent stopped waiting.
    pub fn close(&self, id: u64) {
        self.waiting().remove(&id);
    }

    /// Oldest first, so that the screen can ask again after it reloads.
    pub fn pending(&self) -> Vec<ApprovalRequest> {
        let mut pending: Vec<_> = self
            .waiting()
            .values()
            .map(|(request, _)| request.clone())
            .collect();
        pending.sort_by_key(|request| request.id);
        pending
    }

    fn waiting(
        &self,
    ) -> MutexGuard<'_, HashMap<u64, (ApprovalRequest, oneshot::Sender<ApprovalAnswer>)>> {
        self.waiting
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::domain::{agent::AgentId, project::ProjectId};

    fn seat() -> Seat {
        Seat {
            project_id: ProjectId(Uuid::nil()),
            agent_id: AgentId(Uuid::nil()),
        }
    }

    #[tokio::test]
    async fn the_answer_reaches_who_asked_and_only_once() {
        let approvals = Approvals::default();
        let (request, answer) = approvals.open(seat(), "Hero".into(), String::new(), Vec::new());
        assert_eq!(approvals.pending(), vec![request.clone()]);

        let given = ApprovalAnswer {
            approved: false,
            comment: "more blue".into(),
        };
        assert!(approvals.answer(request.id, given.clone()));
        assert_eq!(answer.await.unwrap(), given);
        assert!(!approvals.answer(request.id, given));
        assert!(approvals.pending().is_empty());
    }

    #[tokio::test]
    async fn an_agent_that_gave_up_cannot_be_answered() {
        let approvals = Approvals::default();
        let (request, answer) = approvals.open(seat(), "Hero".into(), String::new(), Vec::new());
        drop(answer);
        let given = ApprovalAnswer {
            approved: true,
            comment: String::new(),
        };
        assert!(!approvals.answer(request.id, given));
    }
}
