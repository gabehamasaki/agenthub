mod agent_repository;
mod attachment_repository;
mod chat_repository;
mod comment_repository;
mod conversation_repository;
mod godot_settings_repository;
mod meeting_repository;
mod memory_push_repository;
mod memory_repository;
mod model_cache;
mod peer_repository;
mod plugin_repository;
mod project_repository;
mod project_skill_repository;
mod prompt_repository;
mod proposal_repository;
mod review_repository;
mod sandbox_repository;
mod task_repository;
mod team_repository;
mod usage_repository;
mod verification_repository;
mod work_item_repository;
mod work_run_repository;
mod workflow_repository;

use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
};

use rusqlite::{Connection, types::Type};
use uuid::Uuid;

use crate::domain::{repositories::RepositoryError, seat::Seat};

const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_projects_and_agents.sql"),
    include_str!("migrations/0002_tasks_and_conversations.sql"),
    include_str!("migrations/0003_context_handoff.sql"),
    include_str!("migrations/0004_shared_teams.sql"),
    include_str!("migrations/0005_tool_kinds.sql"),
    include_str!("migrations/0006_agent_models.sql"),
    include_str!("migrations/0007_ceo.sql"),
    include_str!("migrations/0008_hub.sql"),
    include_str!("migrations/0009_new_team.sql"),
    include_str!("migrations/0010_voices.sql"),
    include_str!("migrations/0011_candidate_models.sql"),
    include_str!("migrations/0012_cli_models.sql"),
    include_str!("migrations/0013_delegation_and_approval.sql"),
    include_str!("migrations/0014_costumes.sql"),
    include_str!("migrations/0015_work_items.sql"),
    include_str!("migrations/0016_work_item_review_statuses.sql"),
    include_str!("migrations/0017_agent_areas.sql"),
    include_str!("migrations/0018_token_usage.sql"),
    include_str!("migrations/0019_file_changes.sql"),
    include_str!("migrations/0020_plan_entries.sql"),
    include_str!("migrations/0021_review_comments.sql"),
    include_str!("migrations/0022_project_memories.sql"),
    include_str!("migrations/0023_project_skills.sql"),
    include_str!("migrations/0024_work_item_backlog.sql"),
    include_str!("migrations/0025_work_item_attachments.sql"),
    include_str!("migrations/0026_chat_clears.sql"),
    include_str!("migrations/0027_project_permissions.sql"),
    include_str!("migrations/0028_agent_gender.sql"),
    include_str!("migrations/0029_task_work_items.sql"),
    include_str!("migrations/0030_memory_usage.sql"),
    include_str!("migrations/0031_task_report.sql"),
    include_str!("migrations/0032_token_usage_task.sql"),
    include_str!("migrations/0033_work_item_tested_by.sql"),
    include_str!("migrations/0034_project_cycle_cap.sql"),
    include_str!("migrations/0035_project_resume_after_limit.sql"),
    include_str!("migrations/0036_project_folder_names.sql"),
    include_str!("migrations/0037_meetings.sql"),
    include_str!("migrations/0038_meeting_round_tasks.sql"),
    include_str!("migrations/0039_agent_memories.sql"),
    include_str!("migrations/0040_meeting_task_kind.sql"),
    include_str!("migrations/0041_work_item_comments.sql"),
    include_str!("migrations/0042_project_ceo_updates.sql"),
    include_str!("migrations/0043_project_plugins.sql"),
    include_str!("migrations/0044_godot_settings.sql"),
    include_str!("migrations/0045_plugin_detections.sql"),
    include_str!("migrations/0046_work_runs.sql"),
    include_str!("migrations/0047_run_checkpoints_and_protected_paths.sql"),
    include_str!("migrations/0048_verification_gates.sql"),
    include_str!("migrations/0049_work_item_max_effort.sql"),
    include_str!("migrations/0050_project_idle_renewal.sql"),
    include_str!("migrations/0051_memory_push_scope.sql"),
    include_str!("migrations/0052_chat_renewals.sql"),
    include_str!("migrations/0053_meeting_speech_tasks.sql"),
    include_str!("migrations/0054_work_item_dag_and_autonomy.sql"),
    include_str!("migrations/0055_project_auto_merge.sql"),
    include_str!("migrations/0056_dag_proposals_and_playbooks.sql"),
    include_str!("migrations/0057_peer_interactions.sql"),
    include_str!("migrations/0058_project_workflow.sql"),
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
    #[error("updating the database to schema {0} would break references between records")]
    BrokenReferences(isize),
}

pub struct SqliteDatabase {
    connection: Mutex<Connection>,
}

impl SqliteDatabase {
    pub fn open(path: &Path) -> Result<Self, OpenDatabaseError> {
        let mut connection = Connection::open(path)?;
        // Streamed text is saved chunk by chunk, so commits must not wait for the disk.
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        // Migrations rebuild tables that others refer to, so they check the references at the end.
        connection.pragma_update(None, "foreign_keys", false)?;
        migrate(&mut connection)?;
        connection.pragma_update(None, "foreign_keys", true)?;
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
        if transaction
            .prepare("PRAGMA foreign_key_check")?
            .exists([])?
        {
            return Err(OpenDatabaseError::BrokenReferences(version));
        }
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

fn seat_params(seat: Seat) -> [String; 2] {
    [seat.project_id.0.to_string(), seat.agent_id.0.to_string()]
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
        let contents: String = database
            .connection()
            .query_row(
                "SELECT group_concat(content)
                 FROM (SELECT content FROM conversation_entries ORDER BY rowid)",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(contents, "first,second");
    }

    #[test]
    fn shared_teams_migration_keeps_everything_of_each_project() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("agenthub.db");
        let old = Connection::open(&path).unwrap();
        for sql in &MIGRATIONS[..3] {
            old.execute_batch(sql).unwrap();
        }
        old.pragma_update(None, "user_version", 3).unwrap();
        old.execute_batch(
            "INSERT INTO projects (id, name, path) VALUES ('p2', 'Loja', '/2'), ('p1', 'App', '/1');
             INSERT INTO agents
                 (id, project_id, name, role_title, instructions, outfit, provider, reports_to,
                  context_limit_tokens)
             VALUES ('z', 'p2', 'Lia', 'Líder', 'x', 'leader', 'claude', NULL, 90000),
                    ('a', 'p2', 'Zeca', 'Dev', '', 'dev', 'antigravity', 'z', 120000),
                    ('m', 'p1', 'Duda', 'QA', '', 'qa', 'claude', NULL, 120000);
             INSERT INTO tasks (id, assignee_id, description, status, failure_code, failure_detail)
             VALUES ('t2', 'a', 'first', 'failed', 'unexpected', 'boom'),
                    ('t1', 'm', 'second', 'done', NULL, NULL);
             INSERT INTO conversation_entries (id, task_id, kind, content)
             VALUES ('e', 't2', 'text', 'Pronto');
             INSERT INTO agent_chats VALUES ('a', 'antigravity', 's', 10, 100);",
        )
        .unwrap();
        drop(old);

        let database = SqliteDatabase::open(&path).unwrap();
        let connection = database.connection();
        let rows = |sql: &str| -> Vec<String> {
            let mut statement = connection.prepare(sql).unwrap();
            let rows = statement.query_map([], |row| row.get(0)).unwrap();
            rows.collect::<Result<_, _>>().unwrap()
        };
        assert_eq!(
            rows(
                "SELECT project.name || ':' || team.name FROM projects AS project
                 JOIN teams AS team ON team.id = project.team_id ORDER BY project.rowid"
            ),
            ["Loja:Loja", "App:App"]
        );
        assert_eq!(
            rows(
                "SELECT concat_ws('|', team_id, name, reports_to, provider)
                 FROM agents ORDER BY rowid"
            ),
            ["p2|Lia|claude", "p2|Zeca|z|antigravity", "p1|Duda|claude"]
        );
        assert_eq!(
            rows(
                "SELECT concat_ws('|', project_id, assignee_id, description, failure_detail)
                 FROM tasks ORDER BY rowid"
            ),
            ["p2|a|first|boom", "p1|m|second"]
        );
        assert_eq!(rows("SELECT content FROM conversation_entries"), ["Pronto"]);
        assert_eq!(
            rows(
                "SELECT concat_ws('|', project_id, agent_id, session_id, used_tokens) FROM agent_chats"
            ),
            ["p2|a|s|10"]
        );
        let orphan = connection.execute(
            "INSERT INTO projects (id, team_id, name, path) VALUES ('p3', 'nobody', 'X', '/3')",
            [],
        );
        assert!(
            orphan.is_err(),
            "references must be enforced after migrating"
        );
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
