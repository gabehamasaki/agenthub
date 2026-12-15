use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, parse_uuid};
use crate::domain::{
    agent::AgentId,
    memory::{Memory, MemoryId, MemoryUsage},
    project::ProjectId,
    repositories::{MemoryRepository, RepositoryError},
};

const SELECT_MEMORIES: &str = "
    SELECT id, project_id, title, body, author_id, recall_count, last_recalled_at, updated_at
    FROM project_memories";

impl MemoryRepository for SqliteDatabase {
    fn save_memory(&self, memory: &Memory) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO project_memories (id, project_id, title, body, author_id)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (project_id, title) DO UPDATE SET
                 title = excluded.title,
                 body = excluded.body,
                 author_id = excluded.author_id,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![
                memory.id().0.to_string(),
                memory.project_id().0.to_string(),
                memory.title(),
                memory.body(),
                memory.author_id().map(|id| id.0.to_string()),
            ],
        )?;
        Ok(())
    }

    fn find_memory(
        &self,
        project_id: ProjectId,
        title: &str,
    ) -> Result<Option<Memory>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_MEMORIES} WHERE project_id = ?1 AND title = ?2"),
                params![project_id.0.to_string(), title],
                read_memory,
            )
            .optional()?)
    }

    fn memories_of(&self, project_id: ProjectId) -> Result<Vec<Memory>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_MEMORIES} WHERE project_id = ?1 ORDER BY title"
        ))?;
        let memories = statement
            .query_map([project_id.0.to_string()], read_memory)?
            .collect::<Result<_, _>>()?;
        Ok(memories)
    }

    fn record_recall(&self, project_id: ProjectId, title: &str) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE project_memories SET
                 recall_count = recall_count + 1,
                 last_recalled_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE project_id = ?1 AND title = ?2",
            params![project_id.0.to_string(), title],
        )?;
        Ok(())
    }

    fn delete_memory(&self, project_id: ProjectId, title: &str) -> Result<bool, RepositoryError> {
        let deleted = self.connection().execute(
            "DELETE FROM project_memories WHERE project_id = ?1 AND title = ?2",
            params![project_id.0.to_string(), title],
        )?;
        Ok(deleted > 0)
    }
}

fn read_memory(row: &Row) -> rusqlite::Result<Memory> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let author_id: Option<String> = row.get(4)?;
    Ok(Memory::restore(
        MemoryId(parse_uuid(0, &id)?),
        ProjectId(parse_uuid(1, &project_id)?),
        row.get(2)?,
        row.get(3)?,
        author_id
            .map(|author| parse_uuid(4, &author).map(AgentId))
            .transpose()?,
        MemoryUsage {
            recall_count: row.get(5)?,
            last_recalled_at: row.get(6)?,
            updated_at: row.get(7)?,
        },
    ))
}
