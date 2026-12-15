-- A note belongs to the project (owner_id NULL) or to one agent. The same title may exist once for
-- the project and once for each agent, so the old (project_id, title) rule becomes an index that
-- tells owners apart.
CREATE TABLE project_memories_new (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    owner_id TEXT REFERENCES agents (id),
    title TEXT NOT NULL COLLATE NOCASE,
    body TEXT NOT NULL,
    author_id TEXT REFERENCES agents (id),
    recall_count INTEGER NOT NULL DEFAULT 0,
    last_recalled_at TEXT,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

INSERT INTO project_memories_new
    (id, project_id, owner_id, title, body, author_id, recall_count, last_recalled_at, updated_at)
SELECT id, project_id, NULL, title, body, author_id, recall_count, last_recalled_at, updated_at
FROM project_memories;

DROP TABLE project_memories;
ALTER TABLE project_memories_new RENAME TO project_memories;

CREATE UNIQUE INDEX project_memories_by_owner_and_title
    ON project_memories (project_id, ifnull(owner_id, ''), title);
