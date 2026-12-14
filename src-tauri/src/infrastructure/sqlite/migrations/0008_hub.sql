-- What the project is. The kind is known or nothing is.
ALTER TABLE projects ADD COLUMN kind TEXT;
ALTER TABLE projects ADD COLUMN scope TEXT NOT NULL DEFAULT '';

CREATE TABLE project_tags (
    project_id TEXT NOT NULL REFERENCES projects (id),
    position INTEGER NOT NULL,
    tag TEXT NOT NULL,
    PRIMARY KEY (project_id, tag)
) STRICT;

-- The hires that the CEO proposed and the user has not answered, one proposal per project.
CREATE TABLE hire_candidates (
    project_id TEXT NOT NULL REFERENCES projects (id),
    key TEXT NOT NULL,
    position INTEGER NOT NULL,
    name TEXT NOT NULL,
    role_title TEXT NOT NULL,
    instructions TEXT NOT NULL,
    outfit TEXT NOT NULL CHECK (outfit IN ('leader', 'dev', 'qa', 'designer')),
    provider TEXT NOT NULL CHECK (provider IN ('claude', 'antigravity')),
    -- Key of another candidate or id of an agent.
    manager TEXT,
    reason TEXT NOT NULL,
    PRIMARY KEY (project_id, key)
) STRICT;

-- Only the prompts that the user changed. The others come with the app.
CREATE TABLE edited_prompts (
    id TEXT PRIMARY KEY,
    text TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
