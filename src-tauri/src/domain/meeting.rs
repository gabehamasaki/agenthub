use uuid::Uuid;

use super::{agent::AgentId, project::ProjectId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MeetingId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeetingStatus {
    Open,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Owner,
    Agent(AgentId),
}

/// What the CEO was asked when a task was linked to the meeting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeetingTaskKind {
    /// Choose who speaks in the round and in which order.
    Order,
    /// Close a round: summarize what the directors said.
    Round,
    /// A director's turn to speak in a round, after the ones before.
    Speech,
    /// Write the minutes that the owner will approve.
    Minutes,
}

/// A planning meeting between the owner, the CEO and the directors. It goes in rounds: in each one
/// every participant speaks at most once, and the CEO closes it with a summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    id: MeetingId,
    project_id: ProjectId,
    topic: String,
    status: MeetingStatus,
    round: u32,
    minutes: Option<String>,
    participants: Vec<AgentId>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum MeetingError {
    #[error("the meeting needs a topic")]
    BlankTopic,
    #[error("the meeting needs at least one participant")]
    NoParticipants,
    #[error("the minutes cannot be blank")]
    BlankMinutes,
    #[error("there are no minutes to approve")]
    NoMinutes,
    #[error("the meeting is already closed")]
    Closed,
}

pub struct RestoredMeeting {
    pub id: MeetingId,
    pub project_id: ProjectId,
    pub topic: String,
    pub status: MeetingStatus,
    pub round: u32,
    pub minutes: Option<String>,
    pub participants: Vec<AgentId>,
}

impl Meeting {
    pub fn open(
        project_id: ProjectId,
        topic: &str,
        participants: Vec<AgentId>,
    ) -> Result<Self, MeetingError> {
        let topic = topic.trim();
        if topic.is_empty() {
            return Err(MeetingError::BlankTopic);
        }
        if participants.is_empty() {
            return Err(MeetingError::NoParticipants);
        }
        Ok(Self {
            id: MeetingId(Uuid::new_v4()),
            project_id,
            topic: topic.to_owned(),
            status: MeetingStatus::Open,
            round: 1,
            minutes: None,
            participants,
        })
    }

    /// Rebuilds a meeting that was saved. The values were checked when it was opened.
    pub fn restore(parts: RestoredMeeting) -> Self {
        Self {
            id: parts.id,
            project_id: parts.project_id,
            topic: parts.topic,
            status: parts.status,
            round: parts.round,
            minutes: parts.minutes,
            participants: parts.participants,
        }
    }

    pub fn start_next_round(&mut self) -> Result<u32, MeetingError> {
        self.ensure_open()?;
        self.round += 1;
        Ok(self.round)
    }

    /// The CEO's draft of what was decided. The meeting stays open until the owner approves it.
    pub fn propose_minutes(&mut self, minutes: &str) -> Result<(), MeetingError> {
        self.ensure_open()?;
        let minutes = minutes.trim();
        if minutes.is_empty() {
            return Err(MeetingError::BlankMinutes);
        }
        self.minutes = Some(minutes.to_owned());
        Ok(())
    }

    /// The owner said more after the draft, so it no longer holds.
    pub fn discard_minutes(&mut self) {
        if self.status == MeetingStatus::Open {
            self.minutes = None;
        }
    }

    /// Ends the meeting without handing anything to the team. Whatever minutes there are stay.
    pub fn close(&mut self) -> Result<(), MeetingError> {
        self.ensure_open()?;
        self.status = MeetingStatus::Closed;
        Ok(())
    }

    pub fn approve_minutes(&mut self) -> Result<(), MeetingError> {
        self.ensure_open()?;
        if self.minutes.is_none() {
            return Err(MeetingError::NoMinutes);
        }
        self.status = MeetingStatus::Closed;
        Ok(())
    }

    fn ensure_open(&self) -> Result<(), MeetingError> {
        match self.status {
            MeetingStatus::Open => Ok(()),
            MeetingStatus::Closed => Err(MeetingError::Closed),
        }
    }

    pub fn id(&self) -> MeetingId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn topic(&self) -> &str {
        &self.topic
    }

    pub fn status(&self) -> MeetingStatus {
        self.status
    }

    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn minutes(&self) -> Option<&str> {
        self.minutes.as_deref()
    }

    pub fn participants(&self) -> &[AgentId] {
        &self.participants
    }
}

/// One thing said in a meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetingMessage {
    pub meeting_id: MeetingId,
    pub speaker: Speaker,
    pub round: u32,
    pub body: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn participants() -> Vec<AgentId> {
        vec![AgentId(Uuid::new_v4())]
    }

    #[test]
    fn a_meeting_needs_a_topic_and_someone_to_talk_to() {
        let project = ProjectId(Uuid::new_v4());
        let opened = Meeting::open(project, "  Combate do jogo ", participants()).unwrap();
        assert_eq!((opened.topic(), opened.round()), ("Combate do jogo", 1));
        assert_eq!(opened.status(), MeetingStatus::Open);

        let blank = Meeting::open(project, " ", participants());
        assert_eq!(blank.unwrap_err(), MeetingError::BlankTopic);
        let alone = Meeting::open(project, "x", vec![]);
        assert_eq!(alone.unwrap_err(), MeetingError::NoParticipants);
    }

    #[test]
    fn minutes_are_approved_by_the_owner_and_end_the_rounds() {
        let mut meeting = Meeting::open(ProjectId(Uuid::new_v4()), "x", participants()).unwrap();
        assert_eq!(meeting.start_next_round(), Ok(2));
        assert_eq!(meeting.approve_minutes(), Err(MeetingError::NoMinutes));
        assert_eq!(
            meeting.propose_minutes(" ").unwrap_err(),
            MeetingError::BlankMinutes
        );

        meeting.propose_minutes(" Decidido: A ").unwrap();
        assert_eq!(meeting.minutes(), Some("Decidido: A"));
        meeting.discard_minutes();
        assert_eq!(meeting.minutes(), None);

        meeting.propose_minutes("Decidido: B").unwrap();
        meeting.approve_minutes().unwrap();
        assert_eq!(meeting.status(), MeetingStatus::Closed);
        assert_eq!(meeting.start_next_round(), Err(MeetingError::Closed));
        assert_eq!(meeting.propose_minutes("y"), Err(MeetingError::Closed));
        meeting.discard_minutes();
        assert_eq!(meeting.minutes(), Some("Decidido: B"));
    }

    #[test]
    fn the_owner_can_end_the_meeting_without_minutes_or_handing_anything_over() {
        let mut meeting = Meeting::open(ProjectId(Uuid::new_v4()), "x", participants()).unwrap();
        meeting.propose_minutes("Rascunho").unwrap();
        meeting.close().unwrap();
        assert_eq!(meeting.status(), MeetingStatus::Closed);
        assert_eq!(meeting.minutes(), Some("Rascunho"));
        assert_eq!(meeting.close(), Err(MeetingError::Closed));
    }
}
