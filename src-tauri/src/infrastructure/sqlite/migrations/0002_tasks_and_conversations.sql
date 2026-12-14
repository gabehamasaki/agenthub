CREATE TABLE tasks (
    id TEXT PRIMARY KEY,
    assignee_id TEXT NOT NULL REFERENCES agents (id),
    description TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('queued', 'running', 'done', 'failed', 'cancelled')),
    failure_code TEXT,
    failure_detail TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((status = 'failed') = (failure_code IS NOT NULL))
) STRICT;

CREATE INDEX tasks_by_assignee ON tasks (assignee_id);

CREATE TABLE conversation_entries (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks (id),
    kind TEXT NOT NULL CHECK (kind IN ('text', 'tool', 'chat_lost')),
    content TEXT NOT NULL,
    tool_status TEXT CHECK (tool_status IN ('running', 'completed', 'failed')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((kind = 'tool') = (tool_status IS NOT NULL))
) STRICT;

CREATE INDEX conversation_entries_by_task ON conversation_entries (task_id);

CREATE TABLE agent_chats (
    agent_id TEXT PRIMARY KEY REFERENCES agents (id),
    provider TEXT NOT NULL CHECK (provider IN ('claude', 'antigravity')),
    session_id TEXT NOT NULL,
    used_tokens INTEGER,
    window_tokens INTEGER
) STRICT;
