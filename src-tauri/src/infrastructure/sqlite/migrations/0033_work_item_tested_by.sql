-- Who is testing the card, set when the QA takes it from the queue. Empty while it waits.
ALTER TABLE work_items ADD COLUMN tested_by_id TEXT REFERENCES agents (id);
