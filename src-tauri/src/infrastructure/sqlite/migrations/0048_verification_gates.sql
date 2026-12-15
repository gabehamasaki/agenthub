-- The checks that a run must pass before it goes to review (build, tests, lint...).
CREATE TABLE project_gates (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    name TEXT NOT NULL,
    command TEXT NOT NULL,
    timeout_secs INTEGER NOT NULL DEFAULT 180,
    required INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    UNIQUE (project_id, name)
) STRICT;

-- What each try of each gate did. `raw_bytes` against `compacted_bytes` is what the output
-- compactor saved the agent; `summary` is what the agent was told.
CREATE TABLE gate_executions (
    id TEXT PRIMARY KEY,
    run_id TEXT NOT NULL REFERENCES work_runs (id) ON DELETE CASCADE,
    gate_name TEXT NOT NULL,
    attempt INTEGER NOT NULL,
    exit_code INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    raw_bytes INTEGER NOT NULL,
    compacted_bytes INTEGER NOT NULL,
    summary TEXT NOT NULL,
    full_log_path TEXT,
    executed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
CREATE INDEX gate_executions_by_run ON gate_executions (run_id);
