-- Whether the agents go on by themselves when the plan's usage limit resets. On by default.
ALTER TABLE projects ADD COLUMN resumes_after_limit INTEGER NOT NULL DEFAULT 1 CHECK (resumes_after_limit IN (0, 1));
