ALTER TABLE voice_settings ADD COLUMN dictation_provider TEXT NOT NULL DEFAULT 'local';
ALTER TABLE voice_settings ADD COLUMN elevenlabs_api_key TEXT;
