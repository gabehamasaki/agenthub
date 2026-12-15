-- The board card that a task carries out, so the card can follow the task: it moves by itself when
-- the task ends. Tasks of the user and tasks from before this have none.
ALTER TABLE tasks ADD COLUMN work_item_id TEXT REFERENCES work_items (id);
