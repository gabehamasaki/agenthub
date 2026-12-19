CREATE TABLE voice_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    language TEXT,
    read_aloud INTEGER NOT NULL DEFAULT 0,
    speed_percent INTEGER NOT NULL DEFAULT 100,
    send_pause_ms INTEGER NOT NULL DEFAULT 1500,
    push_to_talk TEXT NOT NULL DEFAULT 'Ctrl+Alt'
);
