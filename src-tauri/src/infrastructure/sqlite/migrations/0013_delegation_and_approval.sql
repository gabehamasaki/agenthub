-- The user may let everyone work on a project without asking for permission.
ALTER TABLE projects ADD COLUMN allows_everything INTEGER NOT NULL DEFAULT 0
    CHECK (allows_everything IN (0, 1));

-- A task may come from the one of another agent, who waits for the result. SQLite cannot change a
-- check, so the table is rebuilt. Queues follow the rowid order, which the copy keeps.
CREATE TABLE new_tasks (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    assignee_id TEXT NOT NULL REFERENCES agents (id),
    delegated_from TEXT REFERENCES tasks (id),
    description TEXT NOT NULL,
    status TEXT NOT NULL
        CHECK (status IN ('queued', 'running', 'waiting', 'done', 'failed', 'cancelled')),
    failure_code TEXT,
    failure_detail TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((status = 'failed') = (failure_code IS NOT NULL))
) STRICT;

INSERT INTO new_tasks
    (id, project_id, assignee_id, description, status, failure_code, failure_detail, created_at)
SELECT id, project_id, assignee_id, description, status, failure_code, failure_detail, created_at
FROM tasks
ORDER BY rowid;

DROP TABLE tasks;
ALTER TABLE new_tasks RENAME TO tasks;

CREATE INDEX tasks_by_seat ON tasks (project_id, assignee_id);
CREATE INDEX tasks_by_origin ON tasks (delegated_from) WHERE delegated_from IS NOT NULL;
