-- Cards can wait in testing and, once in a pull request, ready to deploy. SQLite cannot change a
-- check, so the table is rebuilt.
CREATE TABLE new_work_items (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    number INTEGER NOT NULL CHECK (number > 0),
    kind TEXT NOT NULL CHECK (kind IN ('epic', 'story', 'task', 'subtask', 'bug')),
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL
        CHECK (status IN ('todo', 'in_progress', 'testing', 'ready_to_deploy', 'done')),
    parent_id TEXT REFERENCES work_items (id),
    assignee_id TEXT REFERENCES agents (id),
    -- NULL when the user created it.
    reporter_id TEXT REFERENCES agents (id),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (project_id, number)
) STRICT;

INSERT INTO new_work_items
    (id, project_id, number, kind, title, description, status, parent_id, assignee_id,
     reporter_id, created_at)
SELECT id, project_id, number, kind, title, description, status, parent_id, assignee_id,
       reporter_id, created_at
FROM work_items
ORDER BY rowid;

DROP TABLE work_items;
ALTER TABLE new_work_items RENAME TO work_items;
