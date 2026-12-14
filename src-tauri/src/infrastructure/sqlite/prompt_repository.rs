use rusqlite::OptionalExtension;

use super::SqliteDatabase;
use crate::domain::repositories::{PromptRepository, RepositoryError};

impl PromptRepository for SqliteDatabase {
    fn edited_prompt(&self, id: &str) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT text FROM edited_prompts WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .optional()?)
    }

    fn save_prompt(&self, id: &str, text: &str) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO edited_prompts (id, text) VALUES (?1, ?2)
             ON CONFLICT (id) DO UPDATE SET
                 text = excluded.text, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            [id, text],
        )?;
        Ok(())
    }

    fn forget_prompt(&self, id: &str) -> Result<(), RepositoryError> {
        self.connection()
            .execute("DELETE FROM edited_prompts WHERE id = ?1", [id])?;
        Ok(())
    }
}
