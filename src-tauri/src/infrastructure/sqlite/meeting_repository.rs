use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::domain::{
    agent::AgentId,
    meeting::{
        Meeting, MeetingId, MeetingMessage, MeetingStatus, MeetingTaskKind, RestoredMeeting,
        Speaker,
    },
    project::ProjectId,
    repositories::{MeetingRepository, RepositoryError},
    task::TaskId,
};

const SELECT_MEETINGS: &str = "
    SELECT id, project_id, topic, status, round, minutes
    FROM meetings";

impl MeetingRepository for SqliteDatabase {
    fn save_meeting(&self, meeting: &Meeting) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO meetings (id, project_id, topic, status, round, minutes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (id) DO UPDATE SET
                 status = excluded.status,
                 round = excluded.round,
                 minutes = excluded.minutes",
            params![
                meeting.id().0.to_string(),
                meeting.project_id().0.to_string(),
                meeting.topic(),
                status_key(meeting.status()),
                meeting.round(),
                meeting.minutes(),
            ],
        )?;
        for participant in meeting.participants() {
            transaction.execute(
                "INSERT OR IGNORE INTO meeting_participants (meeting_id, agent_id)
                 VALUES (?1, ?2)",
                params![meeting.id().0.to_string(), participant.0.to_string()],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn find_meeting(&self, id: MeetingId) -> Result<Option<Meeting>, RepositoryError> {
        let connection = self.connection();
        let row = connection
            .query_row(
                &format!("{SELECT_MEETINGS} WHERE id = ?1"),
                [id.0.to_string()],
                read_meeting,
            )
            .optional()?;
        row.map(|parts| with_participants(&connection, parts))
            .transpose()
    }

    fn meetings_of(&self, project_id: ProjectId) -> Result<Vec<Meeting>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_MEETINGS} WHERE project_id = ?1 ORDER BY created_at DESC"
        ))?;
        let rows = statement
            .query_map([project_id.0.to_string()], read_meeting)?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(|parts| with_participants(&connection, parts))
            .collect()
    }

    fn append_meeting_message(&self, message: &MeetingMessage) -> Result<(), RepositoryError> {
        let agent_id = match message.speaker {
            Speaker::Owner => None,
            Speaker::Agent(agent_id) => Some(agent_id.0.to_string()),
        };
        self.connection().execute(
            "INSERT INTO meeting_messages (id, meeting_id, agent_id, round, body)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                uuid::Uuid::new_v4().to_string(),
                message.meeting_id.0.to_string(),
                agent_id,
                message.round,
                message.body,
            ],
        )?;
        Ok(())
    }

    fn link_meeting_task(
        &self,
        id: MeetingId,
        task_id: TaskId,
        kind: MeetingTaskKind,
    ) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT OR IGNORE INTO meeting_round_tasks (task_id, meeting_id, kind)
             VALUES (?1, ?2, ?3)",
            params![task_id.0.to_string(), id.0.to_string(), kind_key(kind)],
        )?;
        Ok(())
    }

    fn meeting_of_task(
        &self,
        task_id: TaskId,
    ) -> Result<Option<(MeetingId, MeetingTaskKind)>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT meeting_id, kind FROM meeting_round_tasks WHERE task_id = ?1",
                [task_id.0.to_string()],
                |row| {
                    let id: String = row.get(0)?;
                    let kind: String = row.get(1)?;
                    let kind = match kind.as_str() {
                        "round" => MeetingTaskKind::Round,
                        "order" => MeetingTaskKind::Order,
                        "speech" => MeetingTaskKind::Speech,
                        "minutes" => MeetingTaskKind::Minutes,
                        _ => return Err(invalid_column(1, format!("unknown kind: {kind}"))),
                    };
                    Ok((MeetingId(parse_uuid(0, &id)?), kind))
                },
            )
            .optional()?)
    }

    fn is_writing_minutes(&self, id: MeetingId) -> Result<bool, RepositoryError> {
        Ok(self.connection().query_row(
            "SELECT EXISTS (
                 SELECT 1 FROM meeting_round_tasks link
                 JOIN tasks task ON task.id = link.task_id
                 WHERE link.meeting_id = ?1 AND link.kind = 'minutes'
                   AND task.status IN ('queued', 'running', 'waiting'))",
            [id.0.to_string()],
            |row| row.get(0),
        )?)
    }

    fn save_speaking_order(
        &self,
        id: MeetingId,
        round: u32,
        order: &[AgentId],
    ) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "DELETE FROM meeting_speaking_order WHERE meeting_id = ?1 AND round = ?2",
            params![id.0.to_string(), round],
        )?;
        for (position, agent_id) in order.iter().enumerate() {
            transaction.execute(
                "INSERT INTO meeting_speaking_order (meeting_id, round, position, agent_id)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    id.0.to_string(),
                    round,
                    position as i64,
                    agent_id.0.to_string()
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn speaking_order(&self, id: MeetingId, round: u32) -> Result<Vec<AgentId>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT agent_id FROM meeting_speaking_order
             WHERE meeting_id = ?1 AND round = ?2 ORDER BY position",
        )?;
        let order = statement
            .query_map(params![id.0.to_string(), round], |row| {
                let agent_id: String = row.get(0)?;
                Ok(AgentId(parse_uuid(0, &agent_id)?))
            })?
            .collect::<Result<_, _>>()?;
        Ok(order)
    }

    fn meeting_messages_of(&self, id: MeetingId) -> Result<Vec<MeetingMessage>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT agent_id, round, body
             FROM meeting_messages
             WHERE meeting_id = ?1
             ORDER BY created_at, rowid",
        )?;
        let messages = statement
            .query_map([id.0.to_string()], |row| {
                let agent_id: Option<String> = row.get(0)?;
                let speaker = match agent_id {
                    None => Speaker::Owner,
                    Some(value) => Speaker::Agent(AgentId(parse_uuid(0, &value)?)),
                };
                Ok(MeetingMessage {
                    meeting_id: id,
                    speaker,
                    round: row.get(1)?,
                    body: row.get(2)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(messages)
    }
}

fn read_meeting(row: &Row) -> rusqlite::Result<RestoredMeeting> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let status: String = row.get(3)?;
    Ok(RestoredMeeting {
        id: MeetingId(parse_uuid(0, &id)?),
        project_id: ProjectId(parse_uuid(1, &project_id)?),
        topic: row.get(2)?,
        status: match status.as_str() {
            "open" => MeetingStatus::Open,
            "closed" => MeetingStatus::Closed,
            _ => return Err(invalid_column(3, format!("unknown status: {status}"))),
        },
        round: row.get(4)?,
        minutes: row.get(5)?,
        participants: Vec::new(),
    })
}

fn with_participants(
    connection: &rusqlite::Connection,
    mut parts: RestoredMeeting,
) -> Result<Meeting, RepositoryError> {
    let mut statement = connection.prepare(
        "SELECT agent_id FROM meeting_participants WHERE meeting_id = ?1 ORDER BY rowid",
    )?;
    parts.participants = statement
        .query_map([parts.id.0.to_string()], |row| {
            let agent_id: String = row.get(0)?;
            Ok(AgentId(parse_uuid(0, &agent_id)?))
        })?
        .collect::<Result<_, _>>()?;
    Ok(Meeting::restore(parts))
}

fn kind_key(kind: MeetingTaskKind) -> &'static str {
    match kind {
        MeetingTaskKind::Round => "round",
        MeetingTaskKind::Order => "order",
        MeetingTaskKind::Speech => "speech",
        MeetingTaskKind::Minutes => "minutes",
    }
}

fn status_key(status: MeetingStatus) -> &'static str {
    match status {
        MeetingStatus::Open => "open",
        MeetingStatus::Closed => "closed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn a_meeting_keeps_its_participants_rounds_and_messages() {
        let directory = tempfile::tempdir().unwrap();
        let database = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
        // The projects and agents are other aggregates; only the meeting is being checked.
        database
            .connection()
            .pragma_update(None, "foreign_keys", false)
            .unwrap();
        let ceo = AgentId(Uuid::new_v4());
        let director = AgentId(Uuid::new_v4());
        let project_id = ProjectId(Uuid::new_v4());

        let mut meeting = Meeting::open(project_id, "Combate", vec![ceo, director]).unwrap();
        database.save_meeting(&meeting).unwrap();
        meeting.start_next_round().unwrap();
        meeting.propose_minutes("Decidido: turnos").unwrap();
        meeting.approve_minutes().unwrap();
        database.save_meeting(&meeting).unwrap();
        for (speaker, round, body) in [
            (Speaker::Owner, 1, "Vamos falar de combate"),
            (Speaker::Agent(ceo), 1, "Resumo da rodada"),
        ] {
            let message = MeetingMessage {
                meeting_id: meeting.id(),
                speaker,
                round,
                body: body.into(),
            };
            database.append_meeting_message(&message).unwrap();
        }

        let found = database.find_meeting(meeting.id()).unwrap().unwrap();
        assert_eq!(found, meeting);
        assert_eq!(
            database.meetings_of(project_id).unwrap(),
            vec![meeting.clone()]
        );
        let round_task = TaskId(Uuid::new_v4());
        assert_eq!(database.meeting_of_task(round_task).unwrap(), None);
        database
            .link_meeting_task(meeting.id(), round_task, MeetingTaskKind::Minutes)
            .unwrap();
        assert_eq!(
            database.meeting_of_task(round_task).unwrap(),
            Some((meeting.id(), MeetingTaskKind::Minutes))
        );
        let said = database.meeting_messages_of(meeting.id()).unwrap();
        assert_eq!(
            said.iter()
                .map(|m| (m.speaker, m.body.as_str()))
                .collect::<Vec<_>>(),
            [
                (Speaker::Owner, "Vamos falar de combate"),
                (Speaker::Agent(ceo), "Resumo da rodada")
            ]
        );
    }
}
