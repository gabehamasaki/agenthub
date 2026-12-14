-- The CEO belongs to the company, not to a team, so `team_id` becomes optional. SQLite cannot relax
-- a column, so the table is rebuilt. Lists follow the rowid order, which the copy keeps.
-- `context_limit_tokens` is left out: the limit now comes from the context window of the model.
CREATE TABLE new_agents (
    id TEXT PRIMARY KEY,
    team_id TEXT REFERENCES teams (id),
    name TEXT NOT NULL,
    role_title TEXT NOT NULL,
    instructions TEXT NOT NULL,
    outfit TEXT NOT NULL CHECK (outfit IN ('leader', 'dev', 'qa', 'designer')),
    provider TEXT NOT NULL CHECK (provider IN ('claude', 'antigravity')),
    model TEXT,
    effort TEXT,
    reports_to TEXT REFERENCES agents (id),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (effort IS NULL OR model IS NOT NULL),
    CHECK (team_id IS NOT NULL OR reports_to IS NULL)
) STRICT;

INSERT INTO new_agents
    (id, team_id, name, role_title, instructions, outfit, provider, model, effort, reports_to,
     created_at)
SELECT id, team_id, name, role_title, instructions, outfit, provider, model, effort, reports_to,
       created_at
FROM agents
ORDER BY rowid;

DROP TABLE agents;
ALTER TABLE new_agents RENAME TO agents;

CREATE INDEX agents_by_team ON agents (team_id);
CREATE UNIQUE INDEX single_ceo ON agents ((team_id IS NULL)) WHERE team_id IS NULL;
