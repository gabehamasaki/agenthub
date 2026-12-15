-- The task that a turn spent its tokens on, so a cycle can show what it cost. Empty for what was
-- recorded before this.
ALTER TABLE token_usage ADD COLUMN task_id TEXT REFERENCES tasks (id);

CREATE INDEX token_usage_task ON token_usage (task_id);
