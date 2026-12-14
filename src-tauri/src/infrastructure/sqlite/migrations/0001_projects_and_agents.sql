CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE TABLE agents (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    name TEXT NOT NULL,
    role_title TEXT NOT NULL,
    instructions TEXT NOT NULL,
    outfit TEXT NOT NULL CHECK (outfit IN ('leader', 'dev', 'qa', 'designer')),
    provider TEXT NOT NULL CHECK (provider IN ('claude', 'antigravity')),
    reports_to TEXT REFERENCES agents (id),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX agents_by_project ON agents (project_id);
