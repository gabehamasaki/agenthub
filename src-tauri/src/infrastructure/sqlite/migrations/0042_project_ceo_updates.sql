-- Whether the CEO sends the user a periodic update on the board. On by default.
ALTER TABLE projects ADD COLUMN ceo_updates INTEGER NOT NULL DEFAULT 1 CHECK (ceo_updates IN (0, 1));
