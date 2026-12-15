-- The cards of each project's board: planning above the queue of tasks.
CREATE TABLE work_items (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    number INTEGER NOT NULL CHECK (number > 0),
    kind TEXT NOT NULL CHECK (kind IN ('epic', 'story', 'task', 'subtask', 'bug')),
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('todo', 'in_progress', 'done')),
    parent_id TEXT REFERENCES work_items (id),
    assignee_id TEXT REFERENCES agents (id),
    -- NULL when the user created it.
    reporter_id TEXT REFERENCES agents (id),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (project_id, number)
) STRICT;
