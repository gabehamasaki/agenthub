-- SQLite cannot change a CHECK, so the table is rebuilt to accept the 'plan' kind: the agent's
-- list of steps, saved as JSON. Entries are shown in rowid order, which the copy keeps.
CREATE TABLE new_conversation_entries (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks (id),
    kind TEXT NOT NULL CHECK (kind IN ('text', 'tool', 'chat_lost', 'handoff', 'plan')),
    content TEXT NOT NULL,
    tool_status TEXT CHECK (tool_status IN ('running', 'completed', 'failed')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    tool_kind TEXT
        CHECK (tool_kind IN ('read', 'edit', 'delete', 'move', 'search', 'execute', 'fetch', 'other')),
    tool_changes TEXT,
    CHECK ((kind = 'tool') = (tool_status IS NOT NULL))
) STRICT;

INSERT INTO new_conversation_entries
    (id, task_id, kind, content, tool_status, created_at, tool_kind, tool_changes)
SELECT id, task_id, kind, content, tool_status, created_at, tool_kind, tool_changes
FROM conversation_entries
ORDER BY rowid;

DROP TABLE conversation_entries;
ALTER TABLE new_conversation_entries RENAME TO conversation_entries;
CREATE INDEX conversation_entries_by_task ON conversation_entries (task_id);
