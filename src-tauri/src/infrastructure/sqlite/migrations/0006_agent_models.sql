-- Without a model, the agent uses the one its CLI is set to.
ALTER TABLE agents ADD COLUMN model TEXT;
ALTER TABLE agents ADD COLUMN effort TEXT CHECK (effort IS NULL OR model IS NOT NULL);
