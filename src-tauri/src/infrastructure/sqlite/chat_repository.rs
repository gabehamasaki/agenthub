use rusqlite::{OptionalExtension, Row, params};

use super::{
    SqliteDatabase,
    agent_repository::{provider_text, read_provider},
    parse_uuid, seat_params,
};
use crate::domain::{
    agent::AgentId,
    chat::{Chat, ContextUsage},
    project::ProjectId,
    repositories::{ChatRepository, RepositoryError},
    seat::Seat,
};

impl ChatRepository for SqliteDatabase {
    fn save_chat(&self, chat: &Chat) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO agent_chats 
                 (project_id, agent_id, provider, session_id, used_tokens, window_tokens)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (project_id, agent_id) DO UPDATE SET
                 provider = excluded.provider,
                 session_id = excluded.session_id,
                 used_tokens = excluded.used_tokens,
                 window_tokens = excluded.window_tokens",
            params![
                chat.seat.project_id.0.to_string(),
                chat.seat.agent_id.0.to_string(),
                provider_text(chat.provider),
                chat.session_id,
                chat.context
                    .map(|context| context.used_tokens.cast_signed()),
                chat.context
                    .map(|context| context.window_tokens.cast_signed()),
            ],
        )?;
        Ok(())
    }

    fn chat_of(&self, seat: Seat) -> Result<Option<Chat>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT project_id, agent_id, provider, session_id, used_tokens, window_tokens
                 FROM agent_chats WHERE project_id = ?1 AND agent_id = ?2",
                seat_params(seat),
                read_chat,
            )
            .optional()?)
    }

    fn current_chats(&self) -> Result<Vec<Chat>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT chat.project_id, chat.agent_id, chat.provider, chat.session_id, chat.used_tokens,
                    chat.window_tokens
             FROM agent_chats AS chat
             JOIN agents AS agent ON agent.id = chat.agent_id AND agent.provider = chat.provider",
        )?;
        let chats = statement
            .query_map([], read_chat)?
            .collect::<Result<_, _>>()?;
        Ok(chats)
    }

    fn delete_chat(&self, seat: Seat) -> Result<(), RepositoryError> {
        self.connection().execute(
            "DELETE FROM agent_chats WHERE project_id = ?1 AND agent_id = ?2",
            seat_params(seat),
        )?;
        Ok(())
    }

    fn archive_chat(&self, seat: Seat) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO chat_renewals (project_id, agent_id, renewed_at)
             VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             ON CONFLICT (project_id, agent_id) DO UPDATE SET renewed_at = excluded.renewed_at",
            seat_params(seat),
        )?;
        Ok(())
    }

    fn clear_history(&self, seat: Seat) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "DELETE FROM agent_chats WHERE project_id = ?1 AND agent_id = ?2",
            seat_params(seat),
        )?;
        transaction.execute(
            "INSERT INTO chat_clears (project_id, agent_id, cleared_at)
             VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             ON CONFLICT (project_id, agent_id) DO UPDATE SET cleared_at = excluded.cleared_at",
            seat_params(seat),
        )?;
        transaction.commit()?;
        Ok(())
    }
}

fn read_chat(row: &Row) -> rusqlite::Result<Chat> {
    let project_id: String = row.get(0)?;
    let agent_id: String = row.get(1)?;
    let used: Option<i64> = row.get(4)?;
    let window: Option<i64> = row.get(5)?;
    Ok(Chat {
        seat: Seat {
            project_id: ProjectId(parse_uuid(0, &project_id)?),
            agent_id: AgentId(parse_uuid(1, &agent_id)?),
        },
        provider: read_provider(row, 2)?,
        session_id: row.get(3)?,
        context: used.zip(window).map(|(used, window)| ContextUsage {
            used_tokens: used.cast_unsigned(),
            window_tokens: window.cast_unsigned(),
        }),
    })
}
