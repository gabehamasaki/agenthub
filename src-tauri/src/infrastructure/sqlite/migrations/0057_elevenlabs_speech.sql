ALTER TABLE voice_settings ADD COLUMN speech_provider TEXT NOT NULL DEFAULT 'local';
ALTER TABLE voice_settings ADD COLUMN elevenlabs_model TEXT NOT NULL DEFAULT 'v4';
ALTER TABLE voice_settings ADD COLUMN elevenlabs_voice_id TEXT NOT NULL DEFAULT 'JBFqnCBsd6RMkjVDRZzb';
