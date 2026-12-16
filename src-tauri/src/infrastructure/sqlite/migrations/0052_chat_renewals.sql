-- When an agent's chat was last renewed. Tasks from before it leave the chat and stay as read-only
-- history, but still feed the agent's notes and the reports that cite them.
CREATE TABLE chat_renewals (
    project_id TEXT NOT NULL REFERENCES projects (id),
    agent_id TEXT NOT NULL REFERENCES agents (id),
    renewed_at TEXT NOT NULL,
    PRIMARY KEY (project_id, agent_id)
) STRICT;
