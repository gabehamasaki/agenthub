use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::domain::{
    project::ProjectId,
    repositories::{RepositoryError, ReviewRepository},
    review_comment::{DiffSide, RestoredReviewComment, ReviewComment, ReviewCommentId},
};

const SELECT_COMMENTS: &str = "
    SELECT id, project_id, path, side, first_line, last_line, quoted, body, is_resolved
    FROM review_comments";

impl ReviewRepository for SqliteDatabase {
    fn save_review_comment(&self, comment: &ReviewComment) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO review_comments
                 (id, project_id, path, side, first_line, last_line, quoted, body, is_resolved)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (id) DO UPDATE SET
                 body = excluded.body,
                 is_resolved = excluded.is_resolved",
            params![
                comment.id().0.to_string(),
                comment.project_id().0.to_string(),
                comment.path(),
                side_key(comment.side()),
                comment.first_line(),
                comment.last_line(),
                comment.quoted(),
                comment.body(),
                comment.is_resolved(),
            ],
        )?;
        Ok(())
    }

    fn find_review_comment(
        &self,
        id: ReviewCommentId,
    ) -> Result<Option<ReviewComment>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_COMMENTS} WHERE id = ?1"),
                [id.0.to_string()],
                read_comment,
            )
            .optional()?)
    }

    fn review_comments_of(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<ReviewComment>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_COMMENTS} WHERE project_id = ?1 ORDER BY path, first_line, created_at"
        ))?;
        let comments = statement
            .query_map([project_id.0.to_string()], read_comment)?
            .collect::<Result<_, _>>()?;
        Ok(comments)
    }

    fn delete_review_comment(&self, id: ReviewCommentId) -> Result<(), RepositoryError> {
        self.connection().execute(
            "DELETE FROM review_comments WHERE id = ?1",
            [id.0.to_string()],
        )?;
        Ok(())
    }
}

fn read_comment(row: &Row) -> rusqlite::Result<ReviewComment> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let side: String = row.get(3)?;
    Ok(ReviewComment::restore(RestoredReviewComment {
        id: ReviewCommentId(parse_uuid(0, &id)?),
        project_id: ProjectId(parse_uuid(1, &project_id)?),
        path: row.get(2)?,
        side: match side.as_str() {
            "old" => DiffSide::Old,
            "new" => DiffSide::New,
            _ => return Err(invalid_column(3, format!("unknown side: {side}"))),
        },
        first_line: row.get(4)?,
        last_line: row.get(5)?,
        quoted: row.get(6)?,
        body: row.get(7)?,
        is_resolved: row.get(8)?,
    }))
}

fn side_key(side: DiffSide) -> &'static str {
    match side {
        DiffSide::Old => "old",
        DiffSide::New => "new",
    }
}
