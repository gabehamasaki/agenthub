use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use super::{
    SqliteDatabase, invalid_column, parse_uuid, seat_params,
    task_repository::{VISIBLE_SINCE_CLEAR, shown_filter},
};
use crate::domain::{
    conversation::{
        Entry, EntryContent, EntryId, FileChange, PlanStep, StepStatus, ToolKind, ToolStatus,
    },
    repositories::{ConversationRepository, RepositoryError},
    seat::Seat,
    task::TaskId,
};

impl ConversationRepository for SqliteDatabase {
    fn save_entry(&self, entry: &Entry) -> Result<(), RepositoryError> {
        let plan_text;
        let (kind, content, tool) = match &entry.content {
            EntryContent::Text(text) => ("text", text.as_str(), None),
            EntryContent::Tool {
                kind,
                title,
                status,
                changes,
            } => (
                "tool",
                title.as_str(),
                Some((
                    tool_kind_text(*kind),
                    tool_status_text(*status),
                    changes_text(changes),
                )),
            ),
            EntryContent::ChatLost => ("chat_lost", "", None),
            EntryContent::Handoff(note) => ("handoff", note.as_str(), None),
            EntryContent::Plan(steps) => {
                plan_text = steps_text(steps);
                ("plan", plan_text.as_str(), None)
            }
        };
        let (tool_kind, tool_status, tool_changes) = match tool {
            Some((kind, status, changes)) => (Some(kind), Some(status), changes),
            None => (None, None, None),
        };
        self.connection().execute(
            "INSERT INTO conversation_entries
                 (id, task_id, kind, content, tool_kind, tool_status, tool_changes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (id) DO UPDATE SET
                 content = excluded.content,
                 tool_kind = excluded.tool_kind,
                 tool_status = excluded.tool_status,
                 tool_changes = excluded.tool_changes",
            params![
                entry.id.0.to_string(),
                entry.task_id.0.to_string(),
                kind,
                content,
                tool_kind,
                tool_status,
                tool_changes,
            ],
        )?;
        Ok(())
    }

    fn entries_of(&self, seat: Seat) -> Result<Vec<Entry>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "SELECT entry.id, entry.task_id, entry.kind, entry.content, entry.tool_status,
                    entry.tool_kind, entry.tool_changes
             FROM conversation_entries AS entry
             JOIN tasks AS task ON task.id = entry.task_id
             WHERE task.project_id = ?1 AND task.assignee_id = ?2
                   AND {VISIBLE_SINCE_CLEAR}
             ORDER BY entry.rowid"
        ))?;
        let entries = statement
            .query_map(seat_params(seat), read_entry)?
            .collect::<Result<_, _>>()?;
        Ok(entries)
    }

    fn entries_shown(&self, seat: Seat, archived: bool) -> Result<Vec<Entry>, RepositoryError> {
        let filter = shown_filter(archived);
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "SELECT entry.id, entry.task_id, entry.kind, entry.content, entry.tool_status,
                    entry.tool_kind, entry.tool_changes
             FROM conversation_entries AS entry
             JOIN tasks AS task ON task.id = entry.task_id
             WHERE task.project_id = ?1 AND task.assignee_id = ?2 AND {filter}
             ORDER BY entry.rowid"
        ))?;
        let entries = statement
            .query_map(seat_params(seat), read_entry)?
            .collect::<Result<_, _>>()?;
        Ok(entries)
    }

    fn latest_handoff(&self, seat: Seat) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!(
                    "SELECT entry.content
                 FROM conversation_entries AS entry
                 JOIN tasks AS task ON task.id = entry.task_id
                 WHERE task.project_id = ?1 AND task.assignee_id = ?2 AND entry.kind = 'handoff'
                       AND {VISIBLE_SINCE_CLEAR}
                 ORDER BY entry.rowid DESC LIMIT 1"
                ),
                seat_params(seat),
                |row| row.get(0),
            )
            .optional()?)
    }
}

fn read_entry(row: &Row) -> rusqlite::Result<Entry> {
    let id: String = row.get(0)?;
    let task_id: String = row.get(1)?;
    let kind: String = row.get(2)?;
    let content = match kind.as_str() {
        "text" => EntryContent::Text(row.get(3)?),
        "tool" => EntryContent::Tool {
            kind: read_tool_kind(row)?,
            title: row.get(3)?,
            status: read_tool_status(row)?,
            changes: read_changes(row)?,
        },
        "chat_lost" => EntryContent::ChatLost,
        "handoff" => EntryContent::Handoff(row.get(3)?),
        "plan" => EntryContent::Plan(read_steps(row)?),
        _ => return Err(invalid_column(2, format!("unknown entry kind: {kind}"))),
    };
    Ok(Entry {
        id: EntryId(parse_uuid(0, &id)?),
        task_id: TaskId(parse_uuid(1, &task_id)?),
        content,
    })
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredChange {
    path: String,
    old_text: Option<String>,
    new_text: String,
}

/// `None` keeps calls without changes as small as before.
fn changes_text(changes: &[FileChange]) -> Option<String> {
    if changes.is_empty() {
        return None;
    }
    let stored: Vec<_> = changes
        .iter()
        .map(|change| StoredChange {
            path: change.path.clone(),
            old_text: change.old_text.clone(),
            new_text: change.new_text.clone(),
        })
        .collect();
    Some(serde_json::to_string(&stored).expect("file changes are plain strings"))
}

fn read_changes(row: &Row) -> rusqlite::Result<Vec<FileChange>> {
    let Some(text) = row.get::<_, Option<String>>(6)? else {
        return Ok(Vec::new());
    };
    let stored: Vec<StoredChange> = serde_json::from_str(&text)
        .map_err(|error| invalid_column(6, format!("unreadable file changes: {error}")))?;
    Ok(stored
        .into_iter()
        .map(|change| FileChange {
            path: change.path,
            old_text: change.old_text,
            new_text: change.new_text,
        })
        .collect())
}

#[derive(Serialize, Deserialize)]
struct StoredStep {
    text: String,
    status: String,
}

fn steps_text(steps: &[PlanStep]) -> String {
    let stored: Vec<_> = steps
        .iter()
        .map(|step| StoredStep {
            text: step.text.clone(),
            status: match step.status {
                StepStatus::Pending => "pending",
                StepStatus::InProgress => "in_progress",
                StepStatus::Completed => "completed",
            }
            .to_owned(),
        })
        .collect();
    serde_json::to_string(&stored).expect("steps are plain strings")
}

fn read_steps(row: &Row) -> rusqlite::Result<Vec<PlanStep>> {
    let text: String = row.get(3)?;
    let stored: Vec<StoredStep> = serde_json::from_str(&text)
        .map_err(|error| invalid_column(3, format!("unreadable plan: {error}")))?;
    stored
        .into_iter()
        .map(|step| {
            let status = match step.status.as_str() {
                "pending" => StepStatus::Pending,
                "in_progress" => StepStatus::InProgress,
                "completed" => StepStatus::Completed,
                other => return Err(invalid_column(3, format!("unknown step status: {other}"))),
            };
            Ok(PlanStep {
                text: step.text,
                status,
            })
        })
        .collect()
}

fn read_tool_status(row: &Row) -> rusqlite::Result<ToolStatus> {
    let status: String = row.get(4)?;
    match status.as_str() {
        "running" => Ok(ToolStatus::Running),
        "completed" => Ok(ToolStatus::Completed),
        "failed" => Ok(ToolStatus::Failed),
        _ => Err(invalid_column(4, format!("unknown tool status: {status}"))),
    }
}

fn read_tool_kind(row: &Row) -> rusqlite::Result<ToolKind> {
    let kind: String = row.get(5)?;
    match kind.as_str() {
        "read" => Ok(ToolKind::Read),
        "edit" => Ok(ToolKind::Edit),
        "delete" => Ok(ToolKind::Delete),
        "move" => Ok(ToolKind::Move),
        "search" => Ok(ToolKind::Search),
        "execute" => Ok(ToolKind::Execute),
        "fetch" => Ok(ToolKind::Fetch),
        "other" => Ok(ToolKind::Other),
        _ => Err(invalid_column(5, format!("unknown tool kind: {kind}"))),
    }
}

fn tool_kind_text(kind: ToolKind) -> &'static str {
    match kind {
        ToolKind::Read => "read",
        ToolKind::Edit => "edit",
        ToolKind::Delete => "delete",
        ToolKind::Move => "move",
        ToolKind::Search => "search",
        ToolKind::Execute => "execute",
        ToolKind::Fetch => "fetch",
        ToolKind::Other => "other",
    }
}

fn tool_status_text(status: ToolStatus) -> &'static str {
    match status {
        ToolStatus::Running => "running",
        ToolStatus::Completed => "completed",
        ToolStatus::Failed => "failed",
    }
}
