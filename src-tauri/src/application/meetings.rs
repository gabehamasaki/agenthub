//! The planning meeting: the owner talks, the CEO runs the round and the directors answer him.

use crate::{
    application::{
        prompts::{self, MEETING_ROUND},
        task_runner::TaskRunnerError,
    },
    domain::{
        agent::AgentId,
        meeting::{Meeting, MeetingError, MeetingId, MeetingMessage, Speaker},
        project::ProjectId,
        repositories::{
            AgentRepository, MeetingRepository, ProjectRepository, PromptRepository,
            RepositoryError,
        },
        seat::Seat,
        task::TaskId,
    },
};

#[derive(Debug, thiserror::Error)]
pub enum MeetingsError {
    #[error(transparent)]
    Invalid(#[from] MeetingError),
    #[error("meeting not found")]
    MeetingNotFound,
    #[error("project not found")]
    ProjectNotFound,
    #[error("the CEO is not in the company yet")]
    NoCeo,
    #[error("the message cannot be blank")]
    BlankMessage,
    #[error(transparent)]
    Task(#[from] TaskRunnerError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Gives a task to the agent of the seat and wakes it up. The task runner does it.
pub trait AssignTask {
    fn assign_task(&self, seat: Seat, description: &str) -> Result<TaskId, TaskRunnerError>;
}

pub struct Meetings<'a, S, T> {
    pub store: &'a S,
    pub tasks: &'a T,
}

impl<S, T> Meetings<'_, S, T>
where
    S: MeetingRepository + AgentRepository + ProjectRepository + PromptRepository,
    T: AssignTask,
{
    pub fn open(
        &self,
        project_id: ProjectId,
        topic: &str,
        participants: Vec<AgentId>,
    ) -> Result<Meeting, MeetingsError> {
        ProjectRepository::find(self.store, project_id)?.ok_or(MeetingsError::ProjectNotFound)?;
        let meeting = Meeting::open(project_id, topic, participants)?;
        self.store.save_meeting(&meeting)?;
        Ok(meeting)
    }

    /// Saves what the owner said and hands the round to the CEO, who chooses who answers.
    pub fn owner_says(&self, id: MeetingId, text: &str) -> Result<(), MeetingsError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(MeetingsError::BlankMessage);
        }
        let meeting = self
            .store
            .find_meeting(id)?
            .ok_or(MeetingsError::MeetingNotFound)?;
        if meeting.status() == crate::domain::meeting::MeetingStatus::Closed {
            return Err(MeetingError::Closed.into());
        }
        let ceo = self.store.find_ceo()?.ok_or(MeetingsError::NoCeo)?;
        let project = ProjectRepository::find(self.store, meeting.project_id())?
            .ok_or(MeetingsError::ProjectNotFound)?;

        let said = MeetingMessage {
            meeting_id: id,
            speaker: Speaker::Owner,
            round: meeting.round(),
            body: text.to_owned(),
        };
        self.store.append_meeting_message(&said)?;

        let messages = self.store.meeting_messages_of(id)?;
        let summary = previous_summary(&messages, ceo.id(), meeting.round());
        let directors = self.describe_directors(&meeting, ceo.id())?;
        let round = meeting.round().to_string();
        let request = prompts::render(
            self.store,
            MEETING_ROUND,
            &[
                ("topic", meeting.topic()),
                ("round", &round),
                ("directors", &directors),
                ("summary", &summary),
                ("owner_message", text),
            ],
        )?;
        self.tasks.assign_task(Seat::of(&ceo, &project), &request)?;
        Ok(())
    }

    fn describe_directors(
        &self,
        meeting: &Meeting,
        ceo_id: AgentId,
    ) -> Result<String, RepositoryError> {
        let mut lines = Vec::new();
        for id in meeting.participants().iter().filter(|id| **id != ceo_id) {
            let Some(agent) = AgentRepository::find(self.store, *id)? else {
                continue;
            };
            let profile = agent.profile();
            lines.push(format!("- {} ({})", profile.name, profile.role_title));
        }
        Ok(lines.join("\n"))
    }
}

/// What the CEO wrote to close the round before this one. Empty in the first round.
fn previous_summary(messages: &[MeetingMessage], ceo_id: AgentId, round: u32) -> String {
    messages
        .iter()
        .rev()
        .find(|message| message.speaker == Speaker::Agent(ceo_id) && message.round + 1 == round)
        .map(|message| message.body.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn said(speaker: Speaker, round: u32, body: &str) -> MeetingMessage {
        MeetingMessage {
            meeting_id: MeetingId(Uuid::new_v4()),
            speaker,
            round,
            body: body.into(),
        }
    }

    #[test]
    fn the_next_round_starts_from_the_summary_of_the_one_before() {
        let ceo = AgentId(Uuid::new_v4());
        let director = AgentId(Uuid::new_v4());
        let messages = [
            said(Speaker::Owner, 1, "Combate"),
            said(Speaker::Agent(director), 1, "Turnos"),
            said(Speaker::Agent(ceo), 1, "Resumo 1"),
            said(Speaker::Owner, 2, "E o custo?"),
        ];
        assert_eq!(previous_summary(&messages, ceo, 2), "Resumo 1");
        assert_eq!(previous_summary(&messages, ceo, 1), "");
        assert_eq!(previous_summary(&messages, ceo, 3), "");
    }
}
