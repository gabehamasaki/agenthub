-- Opt-in: a run only merges by itself when the project allows it. Off by default.
ALTER TABLE projects ADD COLUMN auto_merge_enabled INTEGER NOT NULL DEFAULT 0;
