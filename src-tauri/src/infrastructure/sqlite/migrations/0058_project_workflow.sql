-- Opt-in: a task about a card only gets a run and a worktree of its own when the project
-- allows it. Off by default, so projects work as before until someone turns it on.
ALTER TABLE projects ADD COLUMN workflow_enabled INTEGER NOT NULL DEFAULT 0;
