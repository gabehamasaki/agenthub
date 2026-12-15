-- What the agent reported when it finished a task passed on by someone, so that whoever passed it
-- on reads that instead of the last chat message. Empty when it never reported.
ALTER TABLE tasks ADD COLUMN report TEXT;
