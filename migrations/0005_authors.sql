-- Who wrote a message or comment: the author's Keycloak subject (`sub`).
-- Rows written before login existed keep their display name and get NULL here.
ALTER TABLE messages ADD COLUMN author_id TEXT;
ALTER TABLE task_comments ADD COLUMN author_id TEXT;
