ALTER TABLE agents ADD COLUMN context_limit_tokens INTEGER NOT NULL DEFAULT 120000;

-- SQLite cannot change a CHECK, so the table is rebuilt to accept the 'handoff' kind.
-- Entries are shown in rowid order, which the copy keeps.
CREATE TABLE new_conversation_entries (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks (id),
    kind TEXT NOT NULL CHECK (kind IN ('text', 'tool', 'chat_lost', 'handoff')),
    content TEXT NOT NULL,
    tool_status TEXT CHECK (tool_status IN ('running', 'completed', 'failed')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((kind = 'tool') = (tool_status IS NOT NULL))
) STRICT;

INSERT INTO new_conversation_entries (id, task_id, kind, content, tool_status, created_at)
SELECT id, task_id, kind, content, tool_status, created_at
FROM conversation_entries
ORDER BY rowid;

DROP TABLE conversation_entries;
ALTER TABLE new_conversation_entries RENAME TO conversation_entries;
CREATE INDEX conversation_entries_by_task ON conversation_entries (task_id);
