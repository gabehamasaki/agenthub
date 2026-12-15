-- What the agents of a project may do without asking. The old flag only said everything or nothing:
-- projects that trusted everything keep it, the others keep asking, and only new projects start
-- inside the project's folder.
ALTER TABLE projects ADD COLUMN permissions TEXT NOT NULL DEFAULT 'ask'
    CHECK (permissions IN ('ask', 'inside_project', 'everything'));
UPDATE projects SET permissions = 'everything' WHERE allows_everything = 1;
