-- The CEO runs two kinds of task for a meeting: a round, and the minutes for the owner to approve.
ALTER TABLE meeting_round_tasks
    ADD COLUMN kind TEXT NOT NULL DEFAULT 'round' CHECK (kind IN ('round', 'minutes'));
