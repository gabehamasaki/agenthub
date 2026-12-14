-- The last list of models that each CLI gave, shown while the CLI is asked again.
CREATE TABLE cli_models (
    provider TEXT PRIMARY KEY NOT NULL,
    models TEXT NOT NULL,
    checked_at TEXT NOT NULL
);
