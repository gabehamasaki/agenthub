-- The CEO's proposed graph of cards, as JSON, until the user approves or discards it. One per
-- project. `playbook_id` names the built-in playbook that created a card.
CREATE TABLE dag_proposals (
    project_id TEXT PRIMARY KEY REFERENCES projects (id) ON DELETE CASCADE,
    json TEXT NOT NULL
) STRICT;

ALTER TABLE work_items ADD COLUMN playbook_id TEXT;
