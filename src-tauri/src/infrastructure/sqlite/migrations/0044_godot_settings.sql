-- Where the Godot executable of a project is, for the Godot plugin.
CREATE TABLE godot_settings (
    project_id TEXT PRIMARY KEY REFERENCES projects (id),
    executable_path TEXT NOT NULL
) STRICT;
