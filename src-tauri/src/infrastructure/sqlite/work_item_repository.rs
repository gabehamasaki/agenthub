use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::domain::{
    agent::AgentId,
    project::ProjectId,
    repositories::{RepositoryError, WorkItemRepository},
    work_item::{WorkItem, WorkItemId, WorkItemKind, WorkItemStatus},
};

const SELECT_WORK_ITEMS: &str = "
    SELECT id, project_id, number, kind, title, description, status, parent_id, assignee_id,
           reporter_id, tested_by_id
    FROM work_items";

impl WorkItemRepository for SqliteDatabase {
    fn save_work_item(&self, item: &WorkItem) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO work_items
                 (id, project_id, number, kind, title, description, status, parent_id,
                  assignee_id, reporter_id, tested_by_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (id) DO UPDATE SET
                 title = excluded.title,
                 description = excluded.description,
                 status = excluded.status,
                 assignee_id = excluded.assignee_id,
                 tested_by_id = excluded.tested_by_id",
            params![
                item.id().0.to_string(),
                item.project_id().0.to_string(),
                item.number(),
                kind_key(item.kind()),
                item.title(),
                item.description(),
                status_key(item.status()),
                item.parent_id().map(|id| id.0.to_string()),
                item.assignee_id().map(|id| id.0.to_string()),
                item.reporter_id().map(|id| id.0.to_string()),
                item.tested_by().map(|id| id.0.to_string()),
            ],
        )?;
        Ok(())
    }

    fn find_work_item(&self, id: WorkItemId) -> Result<Option<WorkItem>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_WORK_ITEMS} WHERE id = ?1"),
                [id.0.to_string()],
                read_work_item,
            )
            .optional()?)
    }

    fn find_work_item_by_number(
        &self,
        project_id: ProjectId,
        number: u32,
    ) -> Result<Option<WorkItem>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_WORK_ITEMS} WHERE project_id = ?1 AND number = ?2"),
                params![project_id.0.to_string(), number],
                read_work_item,
            )
            .optional()?)
    }

    fn work_items_of(&self, project_id: ProjectId) -> Result<Vec<WorkItem>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_WORK_ITEMS} WHERE project_id = ?1 ORDER BY number"
        ))?;
        let items = statement
            .query_map([project_id.0.to_string()], read_work_item)?
            .collect::<Result<_, _>>()?;
        Ok(items)
    }

    fn next_work_item_number(&self, project_id: ProjectId) -> Result<u32, RepositoryError> {
        Ok(self.connection().query_row(
            "SELECT coalesce(max(number), 0) + 1 FROM work_items WHERE project_id = ?1",
            [project_id.0.to_string()],
            |row| row.get(0),
        )?)
    }
}

fn read_work_item(row: &Row) -> rusqlite::Result<WorkItem> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let kind: String = row.get(3)?;
    let kind = match kind.as_str() {
        "epic" => WorkItemKind::Epic,
        "story" => WorkItemKind::Story,
        "task" => WorkItemKind::Task,
        "subtask" => WorkItemKind::Subtask,
        "bug" => WorkItemKind::Bug,
        _ => return Err(invalid_column(3, format!("unknown work item kind: {kind}"))),
    };
    let status: String = row.get(6)?;
    let status = match status.as_str() {
        "backlog" => WorkItemStatus::Backlog,
        "todo" => WorkItemStatus::Todo,
        "in_progress" => WorkItemStatus::InProgress,
        "testing" => WorkItemStatus::Testing,
        "ready_to_deploy" => WorkItemStatus::ReadyToDeploy,
        "done" => WorkItemStatus::Done,
        _ => {
            return Err(invalid_column(
                6,
                format!("unknown work item status: {status}"),
            ));
        }
    };
    let optional_id = |column: usize| -> rusqlite::Result<Option<uuid::Uuid>> {
        let value: Option<String> = row.get(column)?;
        value.map(|value| parse_uuid(column, &value)).transpose()
    };
    Ok(WorkItem::restore(
        WorkItemId(parse_uuid(0, &id)?),
        ProjectId(parse_uuid(1, &project_id)?),
        row.get(2)?,
        kind,
        row.get(4)?,
        row.get(5)?,
        status,
        optional_id(7)?.map(WorkItemId),
        optional_id(8)?.map(AgentId),
        optional_id(9)?.map(AgentId),
    )
    .with_tested_by(optional_id(10)?.map(AgentId)))
}

fn kind_key(kind: WorkItemKind) -> &'static str {
    match kind {
        WorkItemKind::Epic => "epic",
        WorkItemKind::Story => "story",
        WorkItemKind::Task => "task",
        WorkItemKind::Subtask => "subtask",
        WorkItemKind::Bug => "bug",
    }
}

fn status_key(status: WorkItemStatus) -> &'static str {
    match status {
        WorkItemStatus::Backlog => "backlog",
        WorkItemStatus::Todo => "todo",
        WorkItemStatus::InProgress => "in_progress",
        WorkItemStatus::Testing => "testing",
        WorkItemStatus::ReadyToDeploy => "ready_to_deploy",
        WorkItemStatus::Done => "done",
    }
}
