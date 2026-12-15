use rusqlite::{Row, params};

use super::{SqliteDatabase, parse_uuid};
use crate::domain::{
    agent::AgentId,
    comment::{Comment, CommentId},
    repositories::{CommentRepository, RepositoryError},
    work_item::WorkItemId,
};

impl CommentRepository for SqliteDatabase {
    fn add_comment(&self, comment: &Comment) -> Result<Comment, RepositoryError> {
        let connection = self.connection();
        connection.execute(
            "INSERT INTO work_item_comments (id, work_item_id, author_id, body)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                comment.id().0.to_string(),
                comment.work_item_id().0.to_string(),
                comment.author_id().map(|id| id.0.to_string()),
                comment.body(),
            ],
        )?;
        Ok(connection.query_row(
            "SELECT id, work_item_id, author_id, body, created_at
             FROM work_item_comments WHERE id = ?1",
            [comment.id().0.to_string()],
            read_comment,
        )?)
    }

    fn comments_of(&self, work_item_id: WorkItemId) -> Result<Vec<Comment>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT id, work_item_id, author_id, body, created_at
             FROM work_item_comments WHERE work_item_id = ?1
             ORDER BY created_at, rowid",
        )?;
        let comments = statement
            .query_map([work_item_id.0.to_string()], read_comment)?
            .collect::<Result<_, _>>()?;
        Ok(comments)
    }
}

fn read_comment(row: &Row) -> rusqlite::Result<Comment> {
    let id: String = row.get(0)?;
    let work_item_id: String = row.get(1)?;
    let author_id: Option<String> = row.get(2)?;
    Ok(Comment::restore(
        CommentId(parse_uuid(0, &id)?),
        WorkItemId(parse_uuid(1, &work_item_id)?),
        author_id
            .map(|id| parse_uuid(2, &id).map(AgentId))
            .transpose()?,
        row.get(3)?,
        row.get(4)?,
    ))
}
