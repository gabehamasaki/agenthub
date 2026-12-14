ALTER TABLE conversation_entries ADD COLUMN tool_kind TEXT
    CHECK (tool_kind IN ('read', 'edit', 'delete', 'move', 'search', 'execute', 'fetch', 'other'));

-- What these calls did was not recorded.
UPDATE conversation_entries SET tool_kind = 'other' WHERE kind = 'tool';
