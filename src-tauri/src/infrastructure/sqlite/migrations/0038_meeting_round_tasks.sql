-- The task that the CEO got to run a round of the meeting, to record what came out of it when the
-- task ends.
CREATE TABLE meeting_round_tasks (
    task_id TEXT PRIMARY KEY REFERENCES tasks (id),
    meeting_id TEXT NOT NULL REFERENCES meetings (id) ON DELETE CASCADE
) STRICT;
