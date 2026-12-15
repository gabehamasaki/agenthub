-- The tree of a run's files before an agent's write turn, to put them back as they were.
CREATE TABLE run_checkpoints (
    id TEXT PRIMARY KEY,
    run_id TEXT NOT NULL REFERENCES work_runs (id) ON DELETE CASCADE,
    step_index INTEGER NOT NULL,
    git_tree_oid TEXT NOT NULL,
    label TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (run_id, step_index)
) STRICT;

-- Globs, as a JSON list, of tracked files that agents must not change or commit.
ALTER TABLE projects ADD COLUMN protected_paths_json TEXT;
