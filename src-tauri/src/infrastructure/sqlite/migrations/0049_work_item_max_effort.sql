-- The most effort an agent may ask of its CLI on this card (an effort id such as `high`). NULL: no cap.
ALTER TABLE work_items ADD COLUMN max_effort TEXT;

-- Command rules (a JSON list) that the agents of the project may not run. NULL: the defaults.
ALTER TABLE projects ADD COLUMN sandbox_denylist_json TEXT;
