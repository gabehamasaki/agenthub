-- Plugins that the app found a project needs and turned on by itself. A row is written once, so
-- that a plugin the owner turned off is not turned on again; `acknowledged` is the notice shown.
CREATE TABLE plugin_detections (
    project_id TEXT NOT NULL REFERENCES projects (id),
    plugin_id TEXT NOT NULL,
    acknowledged INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (project_id, plugin_id)
) STRICT;
