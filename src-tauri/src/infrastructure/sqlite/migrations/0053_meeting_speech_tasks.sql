-- A round now has the CEO choose who speaks and in which order, then one director at a time.
-- SQLite cannot change a CHECK, so the table of meeting tasks is rebuilt.
CREATE TABLE meeting_round_tasks_new (
    task_id TEXT PRIMARY KEY REFERENCES tasks (id),
    meeting_id TEXT NOT NULL REFERENCES meetings (id) ON DELETE CASCADE,
    kind TEXT NOT NULL DEFAULT 'round' CHECK (kind IN ('round', 'order', 'speech', 'minutes'))
) STRICT;
INSERT INTO meeting_round_tasks_new (task_id, meeting_id, kind)
    SELECT task_id, meeting_id, kind FROM meeting_round_tasks;
DROP TABLE meeting_round_tasks;
ALTER TABLE meeting_round_tasks_new RENAME TO meeting_round_tasks;

CREATE TABLE meeting_speaking_order (
    meeting_id TEXT NOT NULL REFERENCES meetings (id) ON DELETE CASCADE,
    round INTEGER NOT NULL,
    position INTEGER NOT NULL,
    agent_id TEXT NOT NULL,
    PRIMARY KEY (meeting_id, round, position)
) STRICT;
