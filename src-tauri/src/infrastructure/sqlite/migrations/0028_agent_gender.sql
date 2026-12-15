-- Without a gender, the agent gets one guessed from its name when it is read, and saved on its next edit.
ALTER TABLE agents ADD COLUMN gender TEXT;
