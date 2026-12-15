-- Documents attached to a card, such as a PRD or a TDD. A name is unique in its card, so writing
-- the same name again replaces the document.
CREATE TABLE work_item_attachments (
    id TEXT PRIMARY KEY,
    work_item_id TEXT NOT NULL REFERENCES work_items (id),
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    -- NULL when the user wrote it.
    author_id TEXT REFERENCES agents (id),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (work_item_id, name)
) STRICT;
