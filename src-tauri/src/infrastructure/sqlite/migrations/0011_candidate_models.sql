-- The model and effort the CEO chose for a candidate. Without a model, it uses the CLI's default.
ALTER TABLE hire_candidates ADD COLUMN model TEXT;
ALTER TABLE hire_candidates ADD COLUMN effort TEXT CHECK (effort IS NULL OR model IS NOT NULL);
