-- The files that a tool call changed, as JSON: [{"path", "oldText", "newText"}].
ALTER TABLE conversation_entries ADD COLUMN tool_changes TEXT;
