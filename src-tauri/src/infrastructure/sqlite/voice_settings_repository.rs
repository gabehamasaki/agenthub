use rusqlite::{OptionalExtension, params};

use super::SqliteDatabase;
use crate::domain::{
    repositories::{RepositoryError, VoiceSettingsRepository},
    voice_settings::{DictationModel, DictationProvider, VoiceSettings},
};

impl VoiceSettingsRepository for SqliteDatabase {
    fn voice_settings(&self) -> Result<VoiceSettings, RepositoryError> {
        let stored = self
            .connection()
            .query_row(
                "SELECT language, read_aloud, speed_percent, send_pause_ms, push_to_talk, dictation_model, dictation_provider
                 FROM voice_settings WHERE id = 1",
                [],
                |row| {
                    Ok(VoiceSettings {
                        language: row.get(0)?,
                        read_aloud: row.get(1)?,
                        speed_percent: row.get(2)?,
                        send_pause_ms: row.get(3)?,
                        push_to_talk: row.get(4)?,
                        dictation_model: DictationModel::from_id(&row.get::<_, String>(5)?)
                            .unwrap_or_default(),
                        dictation_provider: DictationProvider::from_id(&row.get::<_, String>(6)?)
                            .unwrap_or_default(),
                    })
                },
            )
            .optional()?;
        Ok(stored.unwrap_or_default())
    }

    fn save_voice_settings(&self, settings: &VoiceSettings) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO voice_settings
                 (id, language, read_aloud, speed_percent, send_pause_ms, push_to_talk, dictation_model, dictation_provider)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (id) DO UPDATE SET
                 language = excluded.language,
                 read_aloud = excluded.read_aloud,
                 speed_percent = excluded.speed_percent,
                 send_pause_ms = excluded.send_pause_ms,
                 push_to_talk = excluded.push_to_talk,
                 dictation_model = excluded.dictation_model,
                 dictation_provider = excluded.dictation_provider",
            params![
                settings.language,
                settings.read_aloud,
                settings.speed_percent,
                settings.send_pause_ms,
                settings.push_to_talk,
                settings.dictation_model.id(),
                settings.dictation_provider.id()
            ],
        )?;
        Ok(())
    }

    fn elevenlabs_api_key(&self) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT elevenlabs_api_key FROM voice_settings WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?
            .flatten())
    }

    fn save_elevenlabs_api_key(&self, api_key: Option<&str>) -> Result<(), RepositoryError> {
        // The language is spelled out so that a row made here keeps the default, not "automatic".
        self.connection().execute(
            "INSERT INTO voice_settings (id, language, elevenlabs_api_key) VALUES (1, 'pt', ?1)
             ON CONFLICT (id) DO UPDATE SET elevenlabs_api_key = excluded.elevenlabs_api_key",
            [api_key],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_the_defaults_and_keeps_what_was_saved() {
        let directory = tempfile::tempdir().unwrap();
        let database = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
        assert_eq!(database.voice_settings().unwrap(), VoiceSettings::default());

        let settings = VoiceSettings::new(
            DictationProvider::ElevenLabs,
            DictationModel::LargeV3Turbo,
            Some("pt".into()),
            true,
            125,
            3000,
            "Ctrl+Shift".into(),
        )
        .unwrap();
        database.save_voice_settings(&settings).unwrap();
        assert_eq!(database.voice_settings().unwrap(), settings);
    }

    #[test]
    fn keeps_and_forgets_the_api_key_without_touching_the_settings() {
        let directory = tempfile::tempdir().unwrap();
        let database = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
        assert_eq!(database.elevenlabs_api_key().unwrap(), None);

        database.save_elevenlabs_api_key(Some("secret")).unwrap();
        assert_eq!(
            database.elevenlabs_api_key().unwrap().as_deref(),
            Some("secret")
        );
        assert_eq!(database.voice_settings().unwrap(), VoiceSettings::default());

        database.save_elevenlabs_api_key(None).unwrap();
        assert_eq!(database.elevenlabs_api_key().unwrap(), None);
    }
}
