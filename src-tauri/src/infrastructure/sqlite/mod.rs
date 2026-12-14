mod agent_repository;
mod chat_repository;
mod conversation_repository;
mod project_repository;
mod task_repository;

use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
};

use rusqlite::{Connection, types::Type};
use uuid::Uuid;

use crate::domain::repositories::RepositoryError;

const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_projects_and_agents.sql"),
    include_str!("migrations/0002_tasks_and_conversations.sql"),
    include_str!("migrations/0003_context_handoff.sql"),
];
// SQLite stores `user_version` as a signed integer.
const SCHEMA_VERSION: isize = MIGRATIONS.len() as isize;

#[derive(Debug, thiserror::Error)]
pub enum OpenDatabaseError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(
        "database was created by a newer version of AgentHub (schema {found}, supported {supported})"
    )]
    NewerSchema { found: isize, supported: isize },
}

pub struct SqliteDatabase {
    connection: Mutex<Connection>,
}

impl SqliteDatabase {
    pub fn open(path: &Path) -> Result<Self, OpenDatabaseError> {
        let mut connection = Connection::open(path)?;
        connection.pragma_update(None, "foreign_keys", true)?;
        // Streamed text is saved chunk by chunk, so commits must not wait for the disk.
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        migrate(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .expect("a database operation panicked")
    }
}

fn migrate(connection: &mut Connection) -> Result<(), OpenDatabaseError> {
    let applied: isize = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if applied > SCHEMA_VERSION {
        return Err(OpenDatabaseError::NewerSchema {
            found: applied,
            supported: SCHEMA_VERSION,
        });
    }
    for (version, sql) in (1..)
        .zip(MIGRATIONS)
        .filter(|(version, _)| *version > applied)
    {
        let transaction = connection.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(())
}

impl From<rusqlite::Error> for RepositoryError {
    fn from(error: rusqlite::Error) -> Self {
        Self(Box::new(error))
    }
}

fn parse_uuid(column: usize, value: &str) -> rusqlite::Result<Uuid> {
    Uuid::parse_str(value).map_err(|error| invalid_column(column, error))
}

fn invalid_column(
    column: usize,
    error: impl Into<Box<dyn std::error::Error + Send + Sync>>,
) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, Type::Text, error.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reopening_keeps_the_schema_version() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("agenthub.db");
        drop(SqliteDatabase::open(&path).unwrap());

        let database = SqliteDatabase::open(&path).unwrap();
        let version: isize = database
            .connection()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn handoff_migration_keeps_existing_conversations_in_order() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("agenthub.db");
        let old = Connection::open(&path).unwrap();
        for sql in &MIGRATIONS[..2] {
            old.execute_batch(sql).unwrap();
        }
        old.pragma_update(None, "user_version", 2).unwrap();
        old.execute_batch(
            "INSERT INTO projects (id, name, path) VALUES ('p', 'AgentHub', '/p');
             INSERT INTO agents (id, project_id, name, role_title, instructions, outfit, provider)
             VALUES ('a', 'p', 'Zeca', 'Dev', '', 'dev', 'claude');
             INSERT INTO tasks (id, assignee_id, description, status) VALUES ('t', 'a', 'x', 'done');
             INSERT INTO conversation_entries (id, task_id, kind, content, tool_status)
             VALUES ('z', 't', 'text', 'first', NULL), ('b', 't', 'tool', 'second', 'completed');",
        )
        .unwrap();
        drop(old);

        let database = SqliteDatabase::open(&path).unwrap();
        let (contents, limit): (String, u32) = database
            .connection()
            .query_row(
                "SELECT (SELECT group_concat(content) FROM
                            (SELECT content FROM conversation_entries ORDER BY rowid)),
                        (SELECT context_limit_tokens FROM agents)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!((contents.as_str(), limit), ("first,second", 120_000));
    }

    #[test]
    fn refuses_a_database_from_a_newer_version() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("agenthub.db");
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        assert!(matches!(
            SqliteDatabase::open(&path),
            Err(OpenDatabaseError::NewerSchema { .. })
        ));
    }
}
