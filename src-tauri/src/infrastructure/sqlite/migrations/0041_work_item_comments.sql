-- Notes on a card, such as what an agent did to fix a bug. Never edited, oldest first.
CREATE TABLE work_item_comments (
    id TEXT PRIMARY KEY,
    work_item_id TEXT NOT NULL REFERENCES work_items (id),
    -- NULL when the user wrote it.
    author_id TEXT REFERENCES agents (id),
    body TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX work_item_comments_by_item ON work_item_comments (work_item_id, created_at);
