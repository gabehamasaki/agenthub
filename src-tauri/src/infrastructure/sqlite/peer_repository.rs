use rusqlite::params;

use super::{SqliteDatabase, parse_uuid};
use crate::{
    domain::{agent::AgentId, repositories::RepositoryError, task::TaskId},
    orchestration::peer_collab::{PeerInteraction, PeerRepository},
};

impl PeerRepository for SqliteDatabase {
    fn record_peer_interaction(
        &self,
        interaction: &PeerInteraction,
    ) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO peer_interactions
                 (run_id, task_id, from_agent_id, to_agent_id, question, answer)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                interaction.run_id.map(|id| id.to_string()),
                interaction.task_id.map(|id| id.0.to_string()),
                interaction.from.0.to_string(),
                interaction.to.0.to_string(),
                interaction.question,
                interaction.answer,
            ],
        )?;
        Ok(())
    }

    fn peer_calls_of_task(&self, task_id: TaskId) -> Result<usize, RepositoryError> {
        let count: i64 = self.connection().query_row(
            "SELECT COUNT(*) FROM peer_interactions WHERE task_id = ?1",
            [task_id.0.to_string()],
            |row| row.get(0),
        )?;
        Ok(count.cast_unsigned() as usize)
    }

    fn peer_interactions_of_task(
        &self,
        task_id: TaskId,
    ) -> Result<Vec<PeerInteraction>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT run_id, from_agent_id, to_agent_id, question, answer
             FROM peer_interactions WHERE task_id = ?1 ORDER BY id",
        )?;
        let interactions = statement
            .query_map([task_id.0.to_string()], |row| {
                let run_id: Option<String> = row.get(0)?;
                let from: String = row.get(1)?;
                let to: String = row.get(2)?;
                Ok(PeerInteraction {
                    run_id: run_id.map(|id| parse_uuid(0, &id)).transpose()?,
                    task_id: Some(task_id),
                    from: AgentId(parse_uuid(1, &from)?),
                    to: AgentId(parse_uuid(2, &to)?),
                    question: row.get(3)?,
                    answer: row.get(4)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(interactions)
    }
}
