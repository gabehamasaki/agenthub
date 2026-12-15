-- The most one cycle of the project may cost, estimated, in millionths of a dollar. Empty: no
-- limit.
ALTER TABLE projects ADD COLUMN cycle_cost_cap_micros INTEGER CHECK (cycle_cost_cap_micros > 0);
