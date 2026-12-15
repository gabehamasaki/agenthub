-- How much each memory is consulted, to tell the living notes from the forgotten ones.
ALTER TABLE project_memories ADD COLUMN recall_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE project_memories ADD COLUMN last_recalled_at TEXT;
