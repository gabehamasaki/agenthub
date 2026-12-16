-- A question one agent asked another with `ask_peer`. `run_id` is empty when the task has no
-- run (the `ask` autonomy mode); `task_id` is the task of whoever asked, so that what the
-- question cost is read from `token_usage` by the same task.
CREATE TABLE peer_interactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT REFERENCES work_runs (id) ON DELETE SET NULL,
    task_id TEXT REFERENCES tasks (id) ON DELETE CASCADE,
    from_agent_id TEXT NOT NULL REFERENCES agents (id),
    to_agent_id TEXT NOT NULL REFERENCES agents (id),
    question TEXT NOT NULL,
    answer TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (run_id IS NOT NULL OR task_id IS NOT NULL)
) STRICT;
CREATE INDEX peer_interactions_by_task ON peer_interactions (task_id);
