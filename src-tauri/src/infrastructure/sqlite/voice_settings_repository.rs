use rusqlite::{OptionalExtension, params};

use super::SqliteDatabase;
use crate::domain::{
    repositories::{RepositoryError, VoiceSettingsRepository},
    voice_settings::{DictationModel, VoiceSettings},
};

impl VoiceSettingsRepository for SqliteDatabase {
    fn voice_settings(&self) -> Result<VoiceSettings, RepositoryError> {
        let stored = self
            .connection()
            .query_row(
                "SELECT language, read_aloud, speed_percent, send_pause_ms, push_to_talk, dictation_model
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
                    })
                },
            )
            .optional()?;
        Ok(stored.unwrap_or_default())
    }

    fn save_voice_settings(&self, settings: &VoiceSettings) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO voice_settings
                 (id, language, read_aloud, speed_percent, send_pause_ms, push_to_talk, dictation_model)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (id) DO UPDATE SET
                 language = excluded.language,
                 read_aloud = excluded.read_aloud,
                 speed_percent = excluded.speed_percent,
                 send_pause_ms = excluded.send_pause_ms,
                 push_to_talk = excluded.push_to_talk,
                 dictation_model = excluded.dictation_model",
            params![
                settings.language,
                settings.read_aloud,
                settings.speed_percent,
                settings.send_pause_ms,
                settings.push_to_talk,
                settings.dictation_model.id()
            ],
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
}
