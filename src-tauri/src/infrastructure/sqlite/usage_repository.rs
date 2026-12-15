use rusqlite::{Row, params};

use super::{SqliteDatabase, parse_uuid, seat_params};
use crate::domain::{
    agent::AgentId,
    project::ProjectId,
    repositories::{RepositoryError, UsageRepository},
    seat::Seat,
    task::TaskId,
    usage::{DailySpend, TokenSpend},
};

impl UsageRepository for SqliteDatabase {
    fn record_spend(
        &self,
        seat: Seat,
        task_id: TaskId,
        spends: &[TokenSpend],
    ) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let [project_id, agent_id] = seat_params(seat);
        {
            let mut insert = transaction.prepare(
                "INSERT INTO token_usage (project_id, agent_id, model, input_tokens, output_tokens,
                                          cache_read_tokens, cache_write_tokens, task_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for spend in spends {
                insert.execute(params![
                    project_id,
                    agent_id,
                    spend.model,
                    spend.input_tokens.cast_signed(),
                    spend.output_tokens.cast_signed(),
                    spend.cache_read_tokens.cast_signed(),
                    spend.cache_write_tokens.cast_signed(),
                    task_id.0.to_string(),
                ])?;
            }
        }
        transaction.commit()?;
        Ok(())
    }

    fn spends_of_task(&self, task_id: TaskId) -> Result<Vec<TokenSpend>, RepositoryError> {
        let spends = self
            .connection()
            .prepare(
                "SELECT model, SUM(input_tokens), SUM(output_tokens), SUM(cache_read_tokens),
                        SUM(cache_write_tokens)
                 FROM token_usage
                 WHERE task_id = ?1
                 GROUP BY model
                 ORDER BY model",
            )?
            .query_map([task_id.0.to_string()], |row| {
                let count = |column: usize| row.get::<_, i64>(column).map(i64::cast_unsigned);
                Ok(TokenSpend {
                    model: row.get(0)?,
                    input_tokens: count(1)?,
                    output_tokens: count(2)?,
                    cache_read_tokens: count(3)?,
                    cache_write_tokens: count(4)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(spends)
    }

    fn daily_spends(
        &self,
        days: Option<u32>,
        utc_offset_minutes: i32,
    ) -> Result<Vec<DailySpend>, RepositoryError> {
        let since = days.map(|days| format!("-{days} days"));
        let offset = format!("{utc_offset_minutes:+} minutes");
        let spends = self
            .connection()
            .prepare(
                "WITH recent AS (
                     SELECT project_id, agent_id, model, input_tokens, output_tokens,
                            cache_read_tokens, cache_write_tokens,
                            date(recorded_at, ?2) AS day
                     FROM token_usage
                     WHERE ?1 IS NULL
                        OR recorded_at >= strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?1)
                 )
                 SELECT recent.day, recent.project_id, projects.name, recent.agent_id, agents.name,
                        recent.model, SUM(recent.input_tokens), SUM(recent.output_tokens),
                        SUM(recent.cache_read_tokens), SUM(recent.cache_write_tokens)
                 FROM recent
                 JOIN projects ON projects.id = recent.project_id
                 JOIN agents ON agents.id = recent.agent_id
                 GROUP BY recent.day, recent.project_id, recent.agent_id, recent.model
                 ORDER BY recent.day, recent.project_id, recent.agent_id, recent.model",
            )?
            .query_map(params![since, offset], read_daily_spend)?
            .collect::<Result<_, _>>()?;
        Ok(spends)
    }
}

fn read_daily_spend(row: &Row<'_>) -> rusqlite::Result<DailySpend> {
    let count = |column: usize| row.get::<_, i64>(column).map(i64::cast_unsigned);
    Ok(DailySpend {
        day: row.get(0)?,
        project_id: ProjectId(parse_uuid(1, &row.get::<_, String>(1)?)?),
        project_name: row.get(2)?,
        agent_id: AgentId(parse_uuid(3, &row.get::<_, String>(3)?)?),
        agent_name: row.get(4)?,
        spend: TokenSpend {
            model: row.get(5)?,
            input_tokens: count(6)?,
            output_tokens: count(7)?,
            cache_read_tokens: count(8)?,
            cache_write_tokens: count(9)?,
        },
    })
}
