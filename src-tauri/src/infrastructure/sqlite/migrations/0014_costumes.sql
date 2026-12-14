-- The costumes are now the ones of the sitcom characters, so the old four are dropped. Without one,
-- the agent gets a costume from its name or id. A candidate is only dressed once hired.
ALTER TABLE agents DROP COLUMN outfit;
ALTER TABLE agents ADD COLUMN outfit TEXT;
ALTER TABLE hire_candidates DROP COLUMN outfit;
