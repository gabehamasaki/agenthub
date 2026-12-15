-- When an idle agent's chat passes this share of the context limit, it is swapped for a note.
-- 0 turns it off.
ALTER TABLE projects ADD COLUMN idle_renewal_percent INTEGER NOT NULL DEFAULT 25 CHECK (idle_renewal_percent BETWEEN 0 AND 100);
