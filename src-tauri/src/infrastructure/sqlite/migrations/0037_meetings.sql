-- A planning meeting: the owner debates a topic with the CEO and the directors in one shared chat,
-- in rounds, until the minutes are approved.
CREATE TABLE meetings (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id),
    topic TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
    round INTEGER NOT NULL DEFAULT 1 CHECK (round >= 1),
    -- Written by the CEO when the meeting ends.
    minutes TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX meetings_by_project ON meetings (project_id, created_at);

CREATE TABLE meeting_participants (
    meeting_id TEXT NOT NULL REFERENCES meetings (id) ON DELETE CASCADE,
    agent_id TEXT NOT NULL REFERENCES agents (id),
    PRIMARY KEY (meeting_id, agent_id)
) STRICT;

-- `agent_id` is empty when the owner spoke.
CREATE TABLE meeting_messages (
    id TEXT PRIMARY KEY,
    meeting_id TEXT NOT NULL REFERENCES meetings (id) ON DELETE CASCADE,
    agent_id TEXT REFERENCES agents (id),
    round INTEGER NOT NULL CHECK (round >= 1),
    body TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX meeting_messages_by_meeting ON meeting_messages (meeting_id, created_at);
