use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, parse_uuid};
use crate::domain::{
    agent::AgentId,
    attachment::{Attachment, AttachmentId},
    repositories::{AttachmentRepository, RepositoryError},
    work_item::WorkItemId,
};

const SELECT_ATTACHMENTS: &str = "
    SELECT id, work_item_id, name, content, author_id
    FROM work_item_attachments";

impl AttachmentRepository for SqliteDatabase {
    fn save_attachment(&self, attachment: &Attachment) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO work_item_attachments (id, work_item_id, name, content, author_id)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (id) DO UPDATE SET name = excluded.name, content = excluded.content",
            params![
                attachment.id().0.to_string(),
                attachment.work_item_id().0.to_string(),
                attachment.name(),
                attachment.content(),
                attachment.author_id().map(|id| id.0.to_string()),
            ],
        )?;
        Ok(())
    }

    fn find_attachment_by_name(
        &self,
        work_item_id: WorkItemId,
        name: &str,
    ) -> Result<Option<Attachment>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_ATTACHMENTS} WHERE work_item_id = ?1 AND name = ?2"),
                params![work_item_id.0.to_string(), name],
                read_attachment,
            )
            .optional()?)
    }

    fn attachments_of(&self, work_item_id: WorkItemId) -> Result<Vec<Attachment>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_ATTACHMENTS} WHERE work_item_id = ?1 ORDER BY created_at, name"
        ))?;
        let attachments = statement
            .query_map([work_item_id.0.to_string()], read_attachment)?
            .collect::<Result<_, _>>()?;
        Ok(attachments)
    }
}

fn read_attachment(row: &Row) -> rusqlite::Result<Attachment> {
    let id: String = row.get(0)?;
    let work_item_id: String = row.get(1)?;
    let author_id: Option<String> = row.get(4)?;
    Ok(Attachment::restore(
        AttachmentId(parse_uuid(0, &id)?),
        WorkItemId(parse_uuid(1, &work_item_id)?),
        row.get(2)?,
        row.get(3)?,
        author_id
            .map(|id| parse_uuid(4, &id).map(AgentId))
            .transpose()?,
    ))
}
