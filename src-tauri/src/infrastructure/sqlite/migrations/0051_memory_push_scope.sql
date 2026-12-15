-- Notes that reach the agent without being asked for: the files they are about, whether every task
-- gets them, the commit they were written at, and when they stop being true.
ALTER TABLE project_memories ADD COLUMN scope_paths_json TEXT;
ALTER TABLE project_memories ADD COLUMN always_inject INTEGER NOT NULL DEFAULT 0;
ALTER TABLE project_memories ADD COLUMN source_commit_sha TEXT;
ALTER TABLE project_memories ADD COLUMN stale INTEGER NOT NULL DEFAULT 0;
ALTER TABLE project_memories ADD COLUMN expires_at TEXT;
-- Each injection also adds to `recall_count`; this tells them apart from the agent's own recalls.
ALTER TABLE project_memories ADD COLUMN injected_count INTEGER NOT NULL DEFAULT 0;

-- What the injected notes may take of a task's prompt, in bytes. NULL: the default.
ALTER TABLE projects ADD COLUMN memory_inject_budget_bytes INTEGER;
