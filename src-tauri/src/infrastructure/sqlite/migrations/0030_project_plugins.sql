-- Optional integrations (see domain::plugin) that the owner turned on for a project.
CREATE TABLE project_plugins (
    project_id TEXT NOT NULL REFERENCES projects (id),
    plugin_id TEXT NOT NULL,
    PRIMARY KEY (project_id, plugin_id)
) STRICT;
