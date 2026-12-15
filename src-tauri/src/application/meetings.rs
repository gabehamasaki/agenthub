//! The planning meeting: the owner talks, the CEO runs the round and the directors answer him.

use crate::{
    application::{
        prompts::{self, MEETING_HANDOFF, MEETING_MINUTES, MEETING_ROUND},
        task_runner::TaskRunnerError,
    },
    domain::{
        agent::AgentId,
        meeting::{
            Meeting, MeetingError, MeetingId, MeetingMessage, MeetingStatus, MeetingTaskKind,
            Speaker,
        },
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
        let mut meeting = self.find_open(id)?;
        let seat = self.ceo_seat(&meeting)?;
        // Talking again puts the draft of the minutes back in question.
        meeting.discard_minutes();
        self.store.save_meeting(&meeting)?;

        let said = MeetingMessage {
            meeting_id: id,
            speaker: Speaker::Owner,
            round: meeting.round(),
            body: text.to_owned(),
        };
        self.store.append_meeting_message(&said)?;

        let messages = self.store.meeting_messages_of(id)?;
        let summary = previous_summary(&messages, seat.agent_id, meeting.round());
        let directors = self.describe_directors(&meeting, seat.agent_id)?;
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
        let task_id = self.tasks.assign_task(seat, &request)?;
        self.store
            .link_meeting_task(id, task_id, MeetingTaskKind::Round)?;
        Ok(())
    }

    /// The owner wants to end: the CEO writes the minutes for him to approve.
    pub fn request_minutes(&self, id: MeetingId) -> Result<(), MeetingsError> {
        let meeting = self.find_open(id)?;
        let seat = self.ceo_seat(&meeting)?;
        let request = prompts::render(self.store, MEETING_MINUTES, &[("topic", meeting.topic())])?;
        let task_id = self.tasks.assign_task(seat, &request)?;
        self.store
            .link_meeting_task(id, task_id, MeetingTaskKind::Minutes)?;
        Ok(())
    }

    /// The owner approved the minutes: the meeting ends and the CEO turns them into cards for the
    /// team.
    pub fn approve_minutes(&self, id: MeetingId) -> Result<(), MeetingsError> {
        let mut meeting = self.find_open(id)?;
        let seat = self.ceo_seat(&meeting)?;
        meeting.approve_minutes()?;
        self.store.save_meeting(&meeting)?;
        let minutes = meeting.minutes().unwrap_or_default();
        let request = prompts::render(
            self.store,
            MEETING_HANDOFF,
            &[("topic", meeting.topic()), ("minutes", minutes)],
        )?;
        self.tasks.assign_task(seat, &request)?;
        Ok(())
    }

    /// The owner ends the meeting and nothing goes to the team: no cards, no task for the CEO.
    pub fn close_meeting(&self, id: MeetingId) -> Result<(), MeetingsError> {
        let mut meeting = self.find_open(id)?;
        meeting.close()?;
        self.store.save_meeting(&meeting)?;
        Ok(())
    }

    fn find_open(&self, id: MeetingId) -> Result<Meeting, MeetingsError> {
        let meeting = self
            .store
            .find_meeting(id)?
            .ok_or(MeetingsError::MeetingNotFound)?;
        match meeting.status() {
            MeetingStatus::Open => Ok(meeting),
            MeetingStatus::Closed => Err(MeetingError::Closed.into()),
        }
    }

    fn ceo_seat(&self, meeting: &Meeting) -> Result<Seat, MeetingsError> {
        let ceo = self.store.find_ceo()?.ok_or(MeetingsError::NoCeo)?;
        let project = ProjectRepository::find(self.store, meeting.project_id())?
            .ok_or(MeetingsError::ProjectNotFound)?;
        Ok(Seat::of(&ceo, &project))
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
