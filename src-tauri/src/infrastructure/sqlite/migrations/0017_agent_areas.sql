-- The part of the team each agent works in. Free text, chosen by the CEO or the user.
ALTER TABLE agents ADD COLUMN area TEXT;
ALTER TABLE hire_candidates ADD COLUMN area TEXT;
