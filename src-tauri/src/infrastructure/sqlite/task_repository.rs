use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid, seat_params};
use crate::domain::{
    agent::AgentId,
    project::ProjectId,
    repositories::{RepositoryError, TaskRepository},
    seat::Seat,
    task::{Origin, Task, TaskFailure, TaskId, TaskStatus},
    work_item::WorkItemId,
};

/// Tasks the user can still see: those after the last time the chat was cleared, or still open.
pub(super) const VISIBLE_SINCE_CLEAR: &str = "(task.created_at >= COALESCE((SELECT cleared_at FROM chat_clears WHERE project_id = task.project_id AND agent_id = task.assignee_id), '') OR task.status IN ('queued', 'running', 'waiting'))";

const OPEN_TASK: &str = "task.status IN ('queued', 'running', 'waiting')";
const RENEWED_AT: &str = "COALESCE((SELECT renewed_at FROM chat_renewals WHERE project_id = task.project_id AND agent_id = task.assignee_id), '')";

/// Which tasks the chat on screen shows (open ones always stay) and which the history shows.
pub(super) fn shown_filter(archived: bool) -> String {
    match archived {
        true => {
            format!("{VISIBLE_SINCE_CLEAR} AND task.created_at < {RENEWED_AT} AND NOT {OPEN_TASK}")
        }
        false => {
            format!("{VISIBLE_SINCE_CLEAR} AND (task.created_at >= {RENEWED_AT} OR {OPEN_TASK})")
        }
    }
}

/// A meeting has a chat of its own: what the owner and the CEO say there, and what the directors
/// answer, never shows up in the main chat of any of them.
const OUTSIDE_MEETINGS: &str = "(task.id NOT IN (SELECT task_id FROM meeting_round_tasks) AND COALESCE(task.delegated_from, '') NOT IN (SELECT task_id FROM meeting_round_tasks))";

const SELECT_TASKS: &str = "
    SELECT task.id, task.project_id, task.assignee_id, task.description, task.status,
           task.failure_code, task.failure_detail, origin.id, origin.assignee_id,
           task.work_item_id, task.report
    FROM tasks AS task
    LEFT JOIN tasks AS origin ON origin.id = task.delegated_from";

impl TaskRepository for SqliteDatabase {
    fn save_task(&self, task: &Task) -> Result<(), RepositoryError> {
        let (status, failure) = match task.status() {
            TaskStatus::Queued => ("queued", None),
            TaskStatus::Running => ("running", None),
            TaskStatus::Waiting => ("waiting", None),
            TaskStatus::Done => ("done", None),
            TaskStatus::Failed(failure) => ("failed", Some(failure)),
            TaskStatus::Cancelled => ("cancelled", None),
        };
        self.connection().execute(
            "INSERT INTO tasks
                 (id, project_id, assignee_id, description, status, failure_code, failure_detail,
                  delegated_from, work_item_id, report)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT (id) DO UPDATE SET
                 status = excluded.status,
                 failure_code = excluded.failure_code,
                 failure_detail = excluded.failure_detail,
                 report = excluded.report",
            params![
                task.id().0.to_string(),
                task.seat().project_id.0.to_string(),
                task.seat().agent_id.0.to_string(),
                task.description(),
                status,
                failure.map(failure_code),
                failure.and_then(failure_detail),
                task.origin().map(|origin| origin.task_id.0.to_string()),
                task.work_item().map(|id| id.0.to_string()),
                task.report(),
            ],
        )?;
        Ok(())
    }

    fn find_task(&self, id: TaskId) -> Result<Option<Task>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_TASKS} WHERE task.id = ?1"),
                [id.0.to_string()],
                read_task,
            )
            .optional()?)
    }

    fn tasks_of(&self, seat: Seat) -> Result<Vec<Task>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!("{SELECT_TASKS} WHERE task.project_id = ?1 AND task.assignee_id = ?2 AND {VISIBLE_SINCE_CLEAR} AND {OUTSIDE_MEETINGS} ORDER BY task.rowid"))?;
        let tasks = statement
            .query_map(seat_params(seat), read_task)?
            .collect::<Result<_, _>>()?;
        Ok(tasks)
    }

    fn tasks_shown(&self, seat: Seat, archived: bool) -> Result<Vec<Task>, RepositoryError> {
        let filter = shown_filter(archived);
        let connection = self.connection();
        let mut statement = connection.prepare(&format!("{SELECT_TASKS} WHERE task.project_id = ?1 AND task.assignee_id = ?2 AND {filter} AND {OUTSIDE_MEETINGS} ORDER BY task.rowid"))?;
        let tasks = statement
            .query_map(seat_params(seat), read_task)?
            .collect::<Result<_, _>>()?;
        Ok(tasks)
    }

    fn queued_tasks_of(&self, agent_id: AgentId) -> Result<Vec<Task>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!("{SELECT_TASKS} WHERE task.assignee_id = ?1 AND task.status = 'queued' ORDER BY task.rowid"))?;
        let tasks = statement
            .query_map([agent_id.0.to_string()], read_task)?
            .collect::<Result<_, _>>()?;
        Ok(tasks)
    }

    fn tasks_delegated_from(&self, id: TaskId) -> Result<Vec<Task>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_TASKS} WHERE task.delegated_from = ?1 ORDER BY task.rowid"
        ))?;
        let tasks = statement
            .query_map([id.0.to_string()], read_task)?
            .collect::<Result<_, _>>()?;
        Ok(tasks)
    }

    fn unfinished_tasks(&self) -> Result<Vec<Task>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!("{SELECT_TASKS} WHERE task.status IN ('queued', 'running', 'waiting') ORDER BY task.rowid"))?;
        let tasks = statement
            .query_map([], read_task)?
            .collect::<Result<_, _>>()?;
        Ok(tasks)
    }
}

fn read_task(row: &Row) -> rusqlite::Result<Task> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let agent_id: String = row.get(2)?;
    let status: String = row.get(4)?;
    let status = match status.as_str() {
        "queued" => TaskStatus::Queued,
        "running" => TaskStatus::Running,
        "waiting" => TaskStatus::Waiting,
        "done" => TaskStatus::Done,
        "failed" => TaskStatus::Failed(read_failure(row)?),
        "cancelled" => TaskStatus::Cancelled,
        _ => return Err(invalid_column(4, format!("unknown task status: {status}"))),
    };
    let origin_id: Option<String> = row.get(7)?;
    let origin = origin_id
        .map(|id| -> rusqlite::Result<_> {
            let delegator_id: String = row.get(8)?;
            Ok(Origin {
                task_id: TaskId(parse_uuid(7, &id)?),
                delegator_id: AgentId(parse_uuid(8, &delegator_id)?),
            })
        })
        .transpose()?;
    let work_item: Option<String> = row.get(9)?;
    let work_item = work_item
        .map(|id| parse_uuid(9, &id).map(WorkItemId))
        .transpose()?;
    Ok(Task::restore(
        TaskId(parse_uuid(0, &id)?),
        Seat {
            project_id: ProjectId(parse_uuid(1, &project_id)?),
            agent_id: AgentId(parse_uuid(2, &agent_id)?),
        },
        origin,
        row.get(3)?,
        status,
    )
    .for_work_item(work_item)
    .with_report(row.get(10)?))
}

fn read_failure(row: &Row) -> rusqlite::Result<TaskFailure> {
    let code: String = row.get(5)?;
    let detail: Option<String> = row.get(6)?;
    match code.as_str() {
        "interrupted" => Ok(TaskFailure::Interrupted),
        "refused" => Ok(TaskFailure::Refused),
        "limit_reached" => Ok(TaskFailure::LimitReached),
        "program_not_found" => Ok(TaskFailure::ProgramNotFound),
        "login_required" => Ok(TaskFailure::LoginRequired),
        "model_unavailable" => Ok(TaskFailure::ModelUnavailable(detail.unwrap_or_default())),
        "unexpected" => Ok(TaskFailure::Unexpected(detail.unwrap_or_default())),
        _ => Err(invalid_column(5, format!("unknown task failure: {code}"))),
    }
}

fn failure_code(failure: &TaskFailure) -> &'static str {
    match failure {
        TaskFailure::Interrupted => "interrupted",
        TaskFailure::Refused => "refused",
        TaskFailure::LimitReached => "limit_reached",
        TaskFailure::ProgramNotFound => "program_not_found",
        TaskFailure::LoginRequired => "login_required",
        TaskFailure::ModelUnavailable(_) => "model_unavailable",
        TaskFailure::Unexpected(_) => "unexpected",
    }
}

fn failure_detail(failure: &TaskFailure) -> Option<&str> {
    match failure {
        TaskFailure::ModelUnavailable(detail) | TaskFailure::Unexpected(detail) => Some(detail),
        _ => None,
    }
}
