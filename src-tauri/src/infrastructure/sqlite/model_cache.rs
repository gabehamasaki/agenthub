use rusqlite::OptionalExtension;
use serde_json::{Value, json};

use super::{SqliteDatabase, agent_repository::provider_text};
use crate::{
    application::ports::{Effort, Model},
    domain::{agent::Provider, repositories::RepositoryError},
};

impl SqliteDatabase {
    /// `None` until the CLI listed its models once.
    pub fn kept_models(&self, provider: Provider) -> Result<Option<Vec<Model>>, RepositoryError> {
        let text: Option<String> = self
            .connection()
            .query_row(
                "SELECT models FROM cli_models WHERE provider = ?1",
                [provider_text(provider)],
                |row| row.get(0),
            )
            .optional()?;
        let Some(text) = text else {
            return Ok(None);
        };
        let saved: Value =
            serde_json::from_str(&text).map_err(|error| RepositoryError(Box::new(error)))?;
        Ok(Some(read_models(&saved)))
    }

    pub fn keep_models(&self, provider: Provider, models: &[Model]) -> Result<(), RepositoryError> {
        let saved: Vec<_> = models
            .iter()
            .map(|model| {
                let efforts: Vec<_> = model
                    .efforts
                    .iter()
                    .map(|effort| json!({ "id": effort.id, "name": effort.name }))
                    .collect();
                json!({ "id": model.id, "name": model.name, "efforts": efforts })
            })
            .collect();
        self.connection().execute(
            "INSERT INTO cli_models (provider, models, checked_at)
             VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
             ON CONFLICT (provider) DO UPDATE SET
                 models = excluded.models,
                 checked_at = excluded.checked_at",
            [provider_text(provider), &Value::from(saved).to_string()],
        )?;
        Ok(())
    }
}

fn read_models(saved: &Value) -> Vec<Model> {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    saved
        .as_array()
        .into_iter()
        .flatten()
        .map(|model| Model {
            id: text(&model["id"]),
            name: text(&model["name"]),
            efforts: model["efforts"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|effort| Effort {
                    id: text(&effort["id"]),
                    name: text(&effort["name"]),
                })
                .collect(),
        })
        .collect()
}
