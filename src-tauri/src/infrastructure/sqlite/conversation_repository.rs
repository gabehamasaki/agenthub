use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid, seat_params};
use crate::domain::{
    conversation::{Entry, EntryContent, EntryId, ToolStatus},
    repositories::{ConversationRepository, RepositoryError},
    seat::Seat,
    task::TaskId,
};

impl ConversationRepository for SqliteDatabase {
    fn save_entry(&self, entry: &Entry) -> Result<(), RepositoryError> {
        let (kind, content, tool_status) = match &entry.content {
            EntryContent::Text(text) => ("text", text.as_str(), None),
            EntryContent::Tool { title, status } => {
                ("tool", title.as_str(), Some(tool_status_text(*status)))
            }
            EntryContent::ChatLost => ("chat_lost", "", None),
            EntryContent::Handoff(note) => ("handoff", note.as_str(), None),
        };
        self.connection().execute(
            "INSERT INTO conversation_entries (id, task_id, kind, content, tool_status)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (id) DO UPDATE SET
                 content = excluded.content,
                 tool_status = excluded.tool_status",
            params![
                entry.id.0.to_string(),
                entry.task_id.0.to_string(),
                kind,
                content,
                tool_status
            ],
        )?;
        Ok(())
    }

    fn entries_of(&self, seat: Seat) -> Result<Vec<Entry>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT entry.id, entry.task_id, entry.kind, entry.content, entry.tool_status
             FROM conversation_entries AS entry
             JOIN tasks AS task ON task.id = entry.task_id
             WHERE task.project_id = ?1 AND task.assignee_id = ?2
             ORDER BY entry.rowid",
        )?;
        let entries = statement
            .query_map(seat_params(seat), read_entry)?
            .collect::<Result<_, _>>()?;
        Ok(entries)
    }

    fn latest_handoff(&self, seat: Seat) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT entry.content
                 FROM conversation_entries AS entry
                 JOIN tasks AS task ON task.id = entry.task_id
                 WHERE task.project_id = ?1 AND task.assignee_id = ?2 AND entry.kind = 'handoff'
                 ORDER BY entry.rowid DESC LIMIT 1",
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
            title: row.get(3)?,
            status: read_tool_status(row)?,
        },
        "chat_lost" => EntryContent::ChatLost,
        "handoff" => EntryContent::Handoff(row.get(3)?),
        _ => return Err(invalid_column(2, format!("unknown entry kind: {kind}"))),
    };
    Ok(Entry {
        id: EntryId(parse_uuid(0, &id)?),
        task_id: TaskId(parse_uuid(1, &task_id)?),
        content,
    })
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

fn tool_status_text(status: ToolStatus) -> &'static str {
    match status {
        ToolStatus::Running => "running",
        ToolStatus::Completed => "completed",
        ToolStatus::Failed => "failed",
    }
}
