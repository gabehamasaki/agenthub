-- One row per open proposal. A name means the people go to a new team for the project.
CREATE TABLE hire_proposals (
    project_id TEXT PRIMARY KEY REFERENCES projects (id),
    new_team_name TEXT
) STRICT;

INSERT INTO hire_proposals (project_id) SELECT DISTINCT project_id FROM hire_candidates;
