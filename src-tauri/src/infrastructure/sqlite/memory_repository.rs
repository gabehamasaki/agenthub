use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, parse_uuid};
use crate::domain::{
    agent::AgentId,
    memory::{Memory, MemoryId, MemoryPush, MemoryUsage},
    project::ProjectId,
    repositories::{MemoryRepository, RepositoryError},
};

const SELECT_MEMORIES: &str = "
    SELECT id, project_id, owner_id, title, body, author_id, recall_count, last_recalled_at,
           updated_at, scope_paths_json, always_inject, source_commit_sha, stale, expires_at,
           injected_count
    FROM project_memories";

/// Matches the owner of a note, where NULL means the project and equals only itself.
const OWNED_BY: &str = "ifnull(owner_id, '') = ifnull(?2, '')";

fn text_of(id: Option<AgentId>) -> Option<String> {
    id.map(|id| id.0.to_string())
}

impl MemoryRepository for SqliteDatabase {
    fn save_memory(&self, memory: &Memory) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO project_memories
                 (id, project_id, owner_id, title, body, author_id, scope_paths_json,
                  always_inject, source_commit_sha, stale, expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (project_id, ifnull(owner_id, ''), title) DO UPDATE SET
                 title = excluded.title,
                 body = excluded.body,
                 author_id = excluded.author_id,
                 scope_paths_json = excluded.scope_paths_json,
                 always_inject = excluded.always_inject,
                 source_commit_sha = excluded.source_commit_sha,
                 stale = excluded.stale,
                 expires_at = excluded.expires_at,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![
                memory.id().0.to_string(),
                memory.project_id().0.to_string(),
                text_of(memory.owner_id()),
                memory.title(),
                memory.body(),
                text_of(memory.author_id()),
                scope_json(&memory.push().scope_paths),
                memory.push().always_inject,
                memory.push().source_commit_sha,
                memory.push().stale,
                memory.push().expires_at,
            ],
        )?;
        Ok(())
    }

    fn find_memory(
        &self,
        project_id: ProjectId,
        owner: Option<AgentId>,
        title: &str,
    ) -> Result<Option<Memory>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_MEMORIES} WHERE project_id = ?1 AND {OWNED_BY} AND title = ?3"),
                params![project_id.0.to_string(), text_of(owner), title],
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

    fn record_recall(
        &self,
        project_id: ProjectId,
        owner: Option<AgentId>,
        title: &str,
    ) -> Result<(), RepositoryError> {
        self.connection().execute(
            &format!(
                "UPDATE project_memories SET
                     recall_count = recall_count + 1,
                     last_recalled_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 WHERE project_id = ?1 AND {OWNED_BY} AND title = ?3"
            ),
            params![project_id.0.to_string(), text_of(owner), title],
        )?;
        Ok(())
    }

    fn delete_memory(
        &self,
        project_id: ProjectId,
        owner: Option<AgentId>,
        title: &str,
    ) -> Result<bool, RepositoryError> {
        let deleted = self.connection().execute(
            &format!(
                "DELETE FROM project_memories WHERE project_id = ?1 AND {OWNED_BY} AND title = ?3"
            ),
            params![project_id.0.to_string(), text_of(owner), title],
        )?;
        Ok(deleted > 0)
    }
}

/// No scope is stored as NULL, not as an empty list.
fn scope_json(paths: &[String]) -> Option<String> {
    (!paths.is_empty()).then(|| serde_json::to_string(paths).expect("strings always serialize"))
}

fn read_agent_id(row: &Row, column: usize) -> rusqlite::Result<Option<AgentId>> {
    let text: Option<String> = row.get(column)?;
    text.map(|text| parse_uuid(column, &text).map(AgentId))
        .transpose()
}

fn read_memory(row: &Row) -> rusqlite::Result<Memory> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let stored: Option<String> = row.get(9)?;
    let scope_paths = match stored {
        Some(json) => {
            serde_json::from_str(&json).map_err(|error| super::invalid_column(9, error))?
        }
        None => Vec::new(),
    };
    Ok(Memory::restore(
        MemoryId(parse_uuid(0, &id)?),
        ProjectId(parse_uuid(1, &project_id)?),
        read_agent_id(row, 2)?,
        row.get(3)?,
        row.get(4)?,
        read_agent_id(row, 5)?,
        MemoryUsage {
            recall_count: row.get(6)?,
            last_recalled_at: row.get(7)?,
            updated_at: row.get(8)?,
        },
    )
    .with_push(MemoryPush {
        scope_paths,
        always_inject: row.get(10)?,
        source_commit_sha: row.get(11)?,
        stale: row.get(12)?,
        expires_at: row.get(13)?,
        injected_count: row.get(14)?,
    }))
}
