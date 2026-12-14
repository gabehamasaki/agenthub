CREATE TABLE teams (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

-- The agents of each project become a team with the project's name. The id is reused because
-- SQLite cannot generate UUIDs.
INSERT INTO teams (id, name, created_at)
SELECT id, name, created_at FROM projects ORDER BY rowid;

-- SQLite cannot add a required reference to a table, so the tables are rebuilt. Lists and queues
-- follow the rowid order, which the copies keep.
CREATE TABLE new_projects (
    id TEXT PRIMARY KEY,
    team_id TEXT NOT NULL REFERENCES teams (id),
    name TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

INSERT INTO new_projects (id, team_id, name, path, created_at)
SELECT id, id, name, path, created_at FROM projects ORDER BY rowid;

CREATE TABLE new_tasks (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    assignee_id TEXT NOT NULL REFERENCES agents (id),
    description TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('queued', 'running', 'done', 'failed', 'cancelled')),
    failure_code TEXT,
    failure_detail TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((status = 'failed') = (failure_code IS NOT NULL))
) STRICT;

INSERT INTO new_tasks
    (id, project_id, assignee_id, description, status, failure_code, failure_detail, created_at)
SELECT task.id, agent.project_id, task.assignee_id, task.description, task.status,
       task.failure_code, task.failure_detail, task.created_at
FROM tasks AS task
JOIN agents AS agent ON agent.id = task.assignee_id
ORDER BY task.rowid;

CREATE TABLE new_agent_chats (
    project_id TEXT NOT NULL REFERENCES projects (id),
    agent_id TEXT NOT NULL REFERENCES agents (id),
    provider TEXT NOT NULL CHECK (provider IN ('claude', 'antigravity')),
    session_id TEXT NOT NULL,
    used_tokens INTEGER,
    window_tokens INTEGER,
    PRIMARY KEY (project_id, agent_id)
) STRICT;

INSERT INTO new_agent_chats
    (project_id, agent_id, provider, session_id, used_tokens, window_tokens)
SELECT agent.project_id, chat.agent_id, chat.provider, chat.session_id, chat.used_tokens,
       chat.window_tokens
FROM agent_chats AS chat
JOIN agents AS agent ON agent.id = chat.agent_id;

CREATE TABLE new_agents (
    id TEXT PRIMARY KEY,
    team_id TEXT NOT NULL REFERENCES teams (id),
    name TEXT NOT NULL,
    role_title TEXT NOT NULL,
    instructions TEXT NOT NULL,
    outfit TEXT NOT NULL CHECK (outfit IN ('leader', 'dev', 'qa', 'designer')),
    provider TEXT NOT NULL CHECK (provider IN ('claude', 'antigravity')),
    reports_to TEXT REFERENCES agents (id),
    context_limit_tokens INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

INSERT INTO new_agents
    (id, team_id, name, role_title, instructions, outfit, provider, reports_to,
     context_limit_tokens, created_at)
SELECT id, project_id, name, role_title, instructions, outfit, provider, reports_to,
       context_limit_tokens, created_at
FROM agents
ORDER BY rowid;

DROP TABLE agent_chats;
DROP TABLE tasks;
DROP TABLE agents;
DROP TABLE projects;
ALTER TABLE new_projects RENAME TO projects;
ALTER TABLE new_agents RENAME TO agents;
ALTER TABLE new_tasks RENAME TO tasks;
ALTER TABLE new_agent_chats RENAME TO agent_chats;

CREATE INDEX agents_by_team ON agents (team_id);
CREATE INDEX tasks_by_seat ON tasks (project_id, assignee_id);
