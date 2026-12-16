//! The planning meeting: the owner talks, the CEO runs the round and the directors answer him.

use crate::{
    application::{
        prompts::{
            self, MEETING_HANDOFF, MEETING_MINUTES, MEETING_ORDER, MEETING_ROUND, MEETING_SPEECH,
        },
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
    #[error("a participant is not in the company anymore")]
    AgentNotFound,
    #[error("the minutes are already being written")]
    MinutesInProgress,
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

    /// Saves what the owner said and gives the turn to the first director.
    pub fn owner_says(&self, id: MeetingId, text: &str) -> Result<(), MeetingsError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(MeetingsError::BlankMessage);
        }
        let mut meeting = self.find_open(id)?;
        // Talking again puts the draft of the minutes back in question.
        meeting.discard_minutes();
        self.store.save_meeting(&meeting)?;
        self.store.append_meeting_message(&MeetingMessage {
            meeting_id: id,
            speaker: Speaker::Owner,
            round: meeting.round(),
            body: text.to_owned(),
        })?;
        let seat = self.ceo_seat(&meeting)?;
        let messages = self.store.meeting_messages_of(id)?;
        let round = meeting.round().to_string();
        let summary = previous_summary(&messages, seat.agent_id, meeting.round());
        let directors = self.describe_directors(&meeting, seat.agent_id)?;
        let request = prompts::render(
            self.store,
            MEETING_ORDER,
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
            .link_meeting_task(id, task_id, MeetingTaskKind::Order)?;
        Ok(())
    }

    /// The CEO chose who speaks: the directors named in its answer, in the order it named them.
    /// An answer that names no one means that everyone speaks, in the order of the table.
    pub fn start_round(&self, id: MeetingId, answer: &str) -> Result<(), MeetingsError> {
        let meeting = self.find_open(id)?;
        let ceo_id = self.ceo_seat(&meeting)?.agent_id;
        let mut named = Vec::new();
        for director in meeting.participants().iter().filter(|d| **d != ceo_id) {
            let Some(agent) = AgentRepository::find(self.store, *director)? else {
                continue;
            };
            let name = agent.profile().name.to_lowercase();
            if let Some(position) = answer.to_lowercase().find(&name) {
                named.push((position, *director));
            }
        }
        named.sort_by_key(|(position, _)| *position);
        let mut order: Vec<AgentId> = named.into_iter().map(|(_, director)| director).collect();
        if order.is_empty() {
            order = meeting
                .participants()
                .iter()
                .copied()
                .filter(|director| *director != ceo_id)
                .collect();
        }
        self.store
            .save_speaking_order(id, meeting.round(), &order)?;
        self.give_turn(id, None)
    }

    /// Gives the turn to the director after `after` (the first one when it is `None`). When
    /// everyone has spoken, the CEO closes the round. Each one sees what the others said before.
    pub fn give_turn(&self, id: MeetingId, after: Option<AgentId>) -> Result<(), MeetingsError> {
        let meeting = self.find_open(id)?;
        let ceo_seat = self.ceo_seat(&meeting)?;
        let directors = self.store.speaking_order(id, meeting.round())?;
        let next = match after {
            None => directors.first(),
            Some(spoke) => directors
                .iter()
                .position(|director| *director == spoke)
                .and_then(|position| directors.get(position + 1)),
        };
        let messages = self.store.meeting_messages_of(id)?;
        let round = meeting.round();
        let round_text = round.to_string();
        let summary = previous_summary(&messages, ceo_seat.agent_id, round);
        let owner_message = last_owner_message(&messages, round);
        let spoken = self.describe_speeches(&messages, round, ceo_seat.agent_id)?;
        let Some(next) = next else {
            let request = prompts::render(
                self.store,
                MEETING_ROUND,
                &[
                    ("topic", meeting.topic()),
                    ("round", &round_text),
                    ("summary", &summary),
                    ("owner_message", &owner_message),
                    ("speeches", &spoken),
                ],
            )?;
            let task_id = self.tasks.assign_task(ceo_seat, &request)?;
            self.store
                .link_meeting_task(id, task_id, MeetingTaskKind::Round)?;
            return Ok(());
        };
        let agent =
            AgentRepository::find(self.store, *next)?.ok_or(MeetingsError::AgentNotFound)?;
        let project = ProjectRepository::find(self.store, meeting.project_id())?
            .ok_or(MeetingsError::ProjectNotFound)?;
        let profile = agent.profile();
        let speaker = format!("{} ({})", profile.name, profile.role_title);
        let earlier = if spoken.is_empty() {
            "Ninguém falou ainda: você abre a rodada.".to_owned()
        } else {
            spoken
        };
        let request = prompts::render(
            self.store,
            MEETING_SPEECH,
            &[
                ("topic", meeting.topic()),
                ("round", &round_text),
                ("speaker", &speaker),
                ("summary", &summary),
                ("owner_message", &owner_message),
                ("earlier", &earlier),
            ],
        )?;
        let task_id = self
            .tasks
            .assign_task(Seat::of(&agent, &project), &request)?;
        self.store
            .link_meeting_task(id, task_id, MeetingTaskKind::Speech)?;
        Ok(())
    }

    /// The owner wants to end: the CEO writes the minutes for him to approve.
    pub fn request_minutes(&self, id: MeetingId) -> Result<(), MeetingsError> {
        let meeting = self.find_open(id)?;
        if self.store.is_writing_minutes(id)? {
            return Err(MeetingsError::MinutesInProgress);
        }
        let seat = self.ceo_seat(&meeting)?;
        let transcript = self.describe_transcript(&meeting, seat.agent_id)?;
        let request = prompts::render(
            self.store,
            MEETING_MINUTES,
            &[("topic", meeting.topic()), ("transcript", &transcript)],
        )?;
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
            lines.push(format!("- {}", self.name_of(*id)?));
        }
        Ok(lines.join("\n"))
    }

    fn name_of(&self, id: AgentId) -> Result<String, RepositoryError> {
        let Some(agent) = AgentRepository::find(self.store, id)? else {
            return Ok("Alguém".to_owned());
        };
        let profile = agent.profile();
        Ok(format!("{} ({})", profile.name, profile.role_title))
    }

    /// What the directors said in the round, in the order they spoke.
    fn describe_speeches(
        &self,
        messages: &[MeetingMessage],
        round: u32,
        ceo_id: AgentId,
    ) -> Result<String, RepositoryError> {
        let mut lines = Vec::new();
        for message in messages.iter().filter(|message| message.round == round) {
            let Speaker::Agent(agent_id) = message.speaker else {
                continue;
            };
            if agent_id == ceo_id {
                continue;
            }
            lines.push(format!("{}: {}", self.name_of(agent_id)?, message.body));
        }
        Ok(lines.join("\n\n"))
    }

    /// What the owner said and the summary of each round. The directors' speeches of a round that
    /// the CEO already summarized stay out, to spare tokens.
    fn describe_transcript(
        &self,
        meeting: &Meeting,
        ceo_id: AgentId,
    ) -> Result<String, RepositoryError> {
        let messages = self.store.meeting_messages_of(meeting.id())?;
        let mut lines = Vec::new();
        for message in &messages {
            let summarized = messages
                .iter()
                .any(|m| m.round == message.round && m.speaker == Speaker::Agent(ceo_id));
            let line = match message.speaker {
                Speaker::Owner => format!("Dono: {}", message.body),
                Speaker::Agent(_) if summarized && message.speaker != Speaker::Agent(ceo_id) => {
                    continue;
                }
                Speaker::Agent(agent_id) => {
                    format!("{}: {}", self.name_of(agent_id)?, message.body)
                }
            };
            lines.push(line);
        }
        Ok(lines.join("\n\n"))
    }
}

/// What the owner said last in the round.
fn last_owner_message(messages: &[MeetingMessage], round: u32) -> String {
    messages
        .iter()
        .rev()
        .find(|message| message.speaker == Speaker::Owner && message.round == round)
        .map(|message| message.body.clone())
        .unwrap_or_default()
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
