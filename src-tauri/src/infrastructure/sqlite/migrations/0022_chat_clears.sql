-- When the user cleared an agent's chat in a project. Tasks and entries from before it are hidden
-- and no longer feed the agent's notes, but stay in the database for the reports that cite them.
CREATE TABLE chat_clears (
    project_id TEXT NOT NULL REFERENCES projects (id),
    agent_id TEXT NOT NULL REFERENCES agents (id),
    cleared_at TEXT NOT NULL,
    PRIMARY KEY (project_id, agent_id)
) STRICT;
