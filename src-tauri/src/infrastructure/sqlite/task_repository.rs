use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::domain::{
    agent::AgentId,
    repositories::{RepositoryError, TaskRepository},
    task::{Task, TaskFailure, TaskId, TaskStatus},
};

impl TaskRepository for SqliteDatabase {
    fn save_task(&self, task: &Task) -> Result<(), RepositoryError> {
        let (status, failure) = match task.status() {
            TaskStatus::Queued => ("queued", None),
            TaskStatus::Running => ("running", None),
            TaskStatus::Done => ("done", None),
            TaskStatus::Failed(failure) => ("failed", Some(failure)),
            TaskStatus::Cancelled => ("cancelled", None),
        };
        self.connection().execute(
            "INSERT INTO tasks (id, assignee_id, description, status, failure_code, failure_detail)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (id) DO UPDATE SET
                 status = excluded.status,
                 failure_code = excluded.failure_code,
                 failure_detail = excluded.failure_detail",
            params![
                task.id().0.to_string(),
                task.assignee().0.to_string(),
                task.description(),
                status,
                failure.map(failure_code),
                failure.and_then(failure_detail),
            ],
        )?;
        Ok(())
    }

    fn find_task(&self, id: TaskId) -> Result<Option<Task>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, assignee_id, description, status, failure_code, failure_detail
                 FROM tasks WHERE id = ?1",
                [id.0.to_string()],
                read_task,
            )
            .optional()?)
    }

    fn tasks_of(&self, assignee: AgentId) -> Result<Vec<Task>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT id, assignee_id, description, status, failure_code, failure_detail
             FROM tasks WHERE assignee_id = ?1 ORDER BY rowid",
        )?;
        let tasks = statement
            .query_map([assignee.0.to_string()], read_task)?
            .collect::<Result<_, _>>()?;
        Ok(tasks)
    }

    fn next_queued_task(&self, assignee: AgentId) -> Result<Option<Task>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, assignee_id, description, status, failure_code, failure_detail
                 FROM tasks WHERE assignee_id = ?1 AND status = 'queued' ORDER BY rowid LIMIT 1",
                [assignee.0.to_string()],
                read_task,
            )
            .optional()?)
    }

    fn unfinished_tasks(&self) -> Result<Vec<Task>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT id, assignee_id, description, status, failure_code, failure_detail
             FROM tasks WHERE status IN ('queued', 'running') ORDER BY rowid",
        )?;
        let tasks = statement
            .query_map([], read_task)?
            .collect::<Result<_, _>>()?;
        Ok(tasks)
    }
}

fn read_task(row: &Row) -> rusqlite::Result<Task> {
    let id: String = row.get(0)?;
    let assignee: String = row.get(1)?;
    let status: String = row.get(3)?;
    let status = match status.as_str() {
        "queued" => TaskStatus::Queued,
        "running" => TaskStatus::Running,
        "done" => TaskStatus::Done,
        "failed" => TaskStatus::Failed(read_failure(row)?),
        "cancelled" => TaskStatus::Cancelled,
        _ => return Err(invalid_column(3, format!("unknown task status: {status}"))),
    };
    Ok(Task::restore(
        TaskId(parse_uuid(0, &id)?),
        AgentId(parse_uuid(1, &assignee)?),
        row.get(2)?,
        status,
    ))
}

fn read_failure(row: &Row) -> rusqlite::Result<TaskFailure> {
    let code: String = row.get(4)?;
    let detail: Option<String> = row.get(5)?;
    match code.as_str() {
        "interrupted" => Ok(TaskFailure::Interrupted),
        "refused" => Ok(TaskFailure::Refused),
        "limit_reached" => Ok(TaskFailure::LimitReached),
        "program_not_found" => Ok(TaskFailure::ProgramNotFound),
        "login_required" => Ok(TaskFailure::LoginRequired),
        "unexpected" => Ok(TaskFailure::Unexpected(detail.unwrap_or_default())),
        _ => Err(invalid_column(4, format!("unknown task failure: {code}"))),
    }
}

fn failure_code(failure: &TaskFailure) -> &'static str {
    match failure {
        TaskFailure::Interrupted => "interrupted",
        TaskFailure::Refused => "refused",
        TaskFailure::LimitReached => "limit_reached",
        TaskFailure::ProgramNotFound => "program_not_found",
        TaskFailure::LoginRequired => "login_required",
        TaskFailure::Unexpected(_) => "unexpected",
    }
}

fn failure_detail(failure: &TaskFailure) -> Option<&str> {
    match failure {
        TaskFailure::Unexpected(detail) => Some(detail),
        _ => None,
    }
}
