use rusqlite::{OptionalExtension, params};

use super::SqliteDatabase;
use crate::domain::{
    repositories::{RepositoryError, VoiceSettingsRepository},
    voice_settings::{
        DictationModel, DictationProvider, ElevenLabsModel, SpeechProvider, VoiceSettings,
    },
};

impl VoiceSettingsRepository for SqliteDatabase {
    fn voice_settings(&self) -> Result<VoiceSettings, RepositoryError> {
        let stored = self
            .connection()
            .query_row(
                "SELECT language, read_aloud, speed_percent, send_pause_ms, push_to_talk, dictation_model, dictation_provider,
                        speech_provider, elevenlabs_model, elevenlabs_voice_id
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
                        speech_provider: SpeechProvider::from_id(&row.get::<_, String>(7)?)
                            .unwrap_or_default(),
                        elevenlabs_model: ElevenLabsModel::from_id(&row.get::<_, String>(8)?)
                            .unwrap_or_default(),
                        elevenlabs_voice_id: row.get(9)?,
                    })
                },
            )
            .optional()?;
        Ok(stored.unwrap_or_default())
    }

    fn save_voice_settings(&self, settings: &VoiceSettings) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO voice_settings
                 (id, language, read_aloud, speed_percent, send_pause_ms, push_to_talk, dictation_model, dictation_provider,
                  speech_provider, elevenlabs_model, elevenlabs_voice_id)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT (id) DO UPDATE SET
                 language = excluded.language,
                 read_aloud = excluded.read_aloud,
                 speed_percent = excluded.speed_percent,
                 send_pause_ms = excluded.send_pause_ms,
                 push_to_talk = excluded.push_to_talk,
                 dictation_model = excluded.dictation_model,
                 dictation_provider = excluded.dictation_provider,
                 speech_provider = excluded.speech_provider,
                 elevenlabs_model = excluded.elevenlabs_model,
                 elevenlabs_voice_id = excluded.elevenlabs_voice_id",
            params![
                settings.language,
                settings.read_aloud,
                settings.speed_percent,
                settings.send_pause_ms,
                settings.push_to_talk,
                settings.dictation_model.id(),
                settings.dictation_provider.id(),
                settings.speech_provider.id(),
                settings.elevenlabs_model.id(),
                settings.elevenlabs_voice_id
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

    fn elevenlabs_key_extras(&self) -> Result<Vec<String>, RepositoryError> {
        let stored: Option<String> = self
            .connection()
            .query_row(
                "SELECT elevenlabs_key_extras FROM voice_settings WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(stored
            .unwrap_or_default()
            .split(',')
            .filter(|permission| !permission.is_empty())
            .map(str::to_owned)
            .collect())
    }

    fn save_elevenlabs_api_key(
        &self,
        api_key: Option<&str>,
        extra_permissions: &[&str],
    ) -> Result<(), RepositoryError> {
        // The language is spelled out so that a row made here keeps the default, not "automatic".
        self.connection().execute(
            "INSERT INTO voice_settings (id, language, elevenlabs_api_key, elevenlabs_key_extras)
             VALUES (1, 'pt', ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET
                 elevenlabs_api_key = excluded.elevenlabs_api_key,
                 elevenlabs_key_extras = excluded.elevenlabs_key_extras",
            params![api_key, extra_permissions.join(",")],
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

        let settings = VoiceSettings {
            dictation_provider: DictationProvider::ElevenLabs,
            dictation_model: DictationModel::LargeV3Turbo,
            language: Some("en".into()),
            read_aloud: true,
            speed_percent: 125,
            send_pause_ms: 3000,
            push_to_talk: "Ctrl+Shift".into(),
            speech_provider: SpeechProvider::ElevenLabs,
            elevenlabs_model: ElevenLabsModel::FlashV2_5,
            elevenlabs_voice_id: "voice-1".into(),
        }
        .validated()
        .unwrap();
        database.save_voice_settings(&settings).unwrap();
        assert_eq!(database.voice_settings().unwrap(), settings);
    }

    #[test]
    fn keeps_and_forgets_the_api_key_without_touching_the_settings() {
        let directory = tempfile::tempdir().unwrap();
        let database = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
        assert_eq!(database.elevenlabs_api_key().unwrap(), None);

        database
            .save_elevenlabs_api_key(Some("secret"), &["user_read", "dubbing_read"])
            .unwrap();
        assert_eq!(
            database.elevenlabs_key_extras().unwrap(),
            ["user_read", "dubbing_read"]
        );
        assert_eq!(
            database.elevenlabs_api_key().unwrap().as_deref(),
            Some("secret")
        );
        assert_eq!(database.voice_settings().unwrap(), VoiceSettings::default());

        database.save_elevenlabs_api_key(None, &[]).unwrap();
        assert!(database.elevenlabs_key_extras().unwrap().is_empty());
        assert_eq!(database.elevenlabs_api_key().unwrap(), None);
    }
}
