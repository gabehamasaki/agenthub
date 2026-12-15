-- What the agents learned about a project and want to keep for later chats. One note per title.
CREATE TABLE project_memories (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    title TEXT NOT NULL COLLATE NOCASE,
    body TEXT NOT NULL,
    author_id TEXT REFERENCES agents (id),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (project_id, title)
) STRICT;
