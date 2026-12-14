use rusqlite::{OptionalExtension, Row, params};

use super::{
    SqliteDatabase,
    agent_repository::{parse_provider, provider_text},
    invalid_column, parse_uuid,
};
use crate::domain::{
    agent::AgentId,
    chat::{Chat, ContextUsage},
    repositories::{ChatRepository, RepositoryError},
};

impl ChatRepository for SqliteDatabase {
    fn save_chat(&self, chat: &Chat) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO agent_chats (agent_id, provider, session_id, used_tokens, window_tokens)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (agent_id) DO UPDATE SET
                 provider = excluded.provider,
                 session_id = excluded.session_id,
                 used_tokens = excluded.used_tokens,
                 window_tokens = excluded.window_tokens",
            params![
                chat.agent_id.0.to_string(),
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

    fn chat_of(&self, agent: AgentId) -> Result<Option<Chat>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT agent_id, provider, session_id, used_tokens, window_tokens
                 FROM agent_chats WHERE agent_id = ?1",
                [agent.0.to_string()],
                read_chat,
            )
            .optional()?)
    }

    fn current_chats(&self) -> Result<Vec<Chat>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT chat.agent_id, chat.provider, chat.session_id, chat.used_tokens,
                    chat.window_tokens
             FROM agent_chats AS chat
             JOIN agents AS agent ON agent.id = chat.agent_id AND agent.provider = chat.provider",
        )?;
        let chats = statement
            .query_map([], read_chat)?
            .collect::<Result<_, _>>()?;
        Ok(chats)
    }

    fn delete_chat(&self, agent: AgentId) -> Result<(), RepositoryError> {
        self.connection().execute(
            "DELETE FROM agent_chats WHERE agent_id = ?1",
            [agent.0.to_string()],
        )?;
        Ok(())
    }
}

fn read_chat(row: &Row) -> rusqlite::Result<Chat> {
    let agent_id: String = row.get(0)?;
    let provider: String = row.get(1)?;
    let used: Option<i64> = row.get(3)?;
    let window: Option<i64> = row.get(4)?;
    Ok(Chat {
        agent_id: AgentId(parse_uuid(0, &agent_id)?),
        provider: parse_provider(&provider)
            .ok_or_else(|| invalid_column(1, format!("unknown provider: {provider}")))?,
        session_id: row.get(2)?,
        context: used.zip(window).map(|(used, window)| ContextUsage {
            used_tokens: used.cast_unsigned(),
            window_tokens: window.cast_unsigned(),
        }),
    })
}
