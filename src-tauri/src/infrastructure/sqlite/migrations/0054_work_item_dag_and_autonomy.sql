-- `work_item_id` waits for `depends_on_id` to be done. A cycle is refused before it is saved.
-- `autonomy_mode` holds an `AutonomyMode` key. `last_activity_at` (unix seconds) lets the engine
-- tell a run whose agent went quiet; `queued_for_merge_at` orders the merge queue.
CREATE TABLE work_item_dependencies (
    work_item_id TEXT NOT NULL REFERENCES work_items (id) ON DELETE CASCADE,
    depends_on_id TEXT NOT NULL REFERENCES work_items (id) ON DELETE CASCADE,
    PRIMARY KEY (work_item_id, depends_on_id),
    CHECK (work_item_id <> depends_on_id)
) STRICT;
CREATE INDEX work_item_dependencies_by_target ON work_item_dependencies (depends_on_id);

ALTER TABLE work_items ADD COLUMN autonomy_mode TEXT NOT NULL DEFAULT 'supervised';
ALTER TABLE work_runs ADD COLUMN last_activity_at INTEGER;
ALTER TABLE work_runs ADD COLUMN queued_for_merge_at INTEGER;
