-- One execution of a card in its own git worktree. `status` holds a `RunStatus` key. A worktree
-- that could not be removed (on Windows a handle may still be open) keeps `cleanup_pending` until
-- the next boot sweeps it. `pending_note` is what the agent's next turn must be told.
CREATE TABLE work_runs (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    work_item_id TEXT NOT NULL REFERENCES work_items (id) ON DELETE CASCADE,
    agent_id TEXT NOT NULL REFERENCES agents (id),
    -- Names one arm of a future A/B comparison.
    variant_label TEXT,
    branch_name TEXT,
    base_commit TEXT,
    worktree_path TEXT,
    status TEXT NOT NULL,
    fix_attempts INTEGER NOT NULL DEFAULT 0,
    cleanup_pending INTEGER NOT NULL DEFAULT 0,
    pending_note TEXT,
    started_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    finished_at TEXT
) STRICT;
CREATE INDEX work_runs_by_item ON work_runs (work_item_id);
