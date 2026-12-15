-- Boards with configurable columns replace the fixed task status list.

CREATE TABLE boards (
    id         UUID PRIMARY KEY,
    slug       TEXT UNIQUE NOT NULL,
    name       TEXT NOT NULL,
    channel_id UUID REFERENCES channels(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE board_columns (
    id       UUID PRIMARY KEY,
    board_id UUID NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    key      TEXT NOT NULL,
    name     TEXT NOT NULL,
    position INT NOT NULL,
    UNIQUE (board_id, key),
    UNIQUE (board_id, id),
    -- Deferred so a reorder can swap positions inside one transaction.
    CONSTRAINT board_columns_position_key UNIQUE (board_id, position) DEFERRABLE INITIALLY DEFERRED
);

-- Existing tasks move to a seeded board whose columns mirror the old statuses.
-- This is ordinary data: it can be renamed or reconfigured through the API.
INSERT INTO boards (id, slug, name) VALUES (gen_random_uuid(), 'default', 'Default board');
INSERT INTO board_columns (id, board_id, key, name, position)
SELECT gen_random_uuid(), b.id, c.key, c.name, c.position
FROM boards b
CROSS JOIN (VALUES ('todo', 'To Do', 0), ('in_progress', 'In Progress', 1), ('done', 'Done', 2))
    AS c(key, name, position)
WHERE b.slug = 'default';

ALTER TABLE tasks ADD COLUMN board_id UUID REFERENCES boards(id);
ALTER TABLE tasks ADD COLUMN column_id UUID;

UPDATE tasks t
SET board_id = c.board_id, column_id = c.id
FROM board_columns c
JOIN boards b ON b.id = c.board_id
WHERE b.slug = 'default' AND c.key = t.status;

ALTER TABLE tasks ALTER COLUMN board_id SET NOT NULL;
ALTER TABLE tasks ALTER COLUMN column_id SET NOT NULL;
-- A task's column must belong to the task's board; non-empty columns cannot be deleted.
ALTER TABLE tasks ADD CONSTRAINT tasks_column_fk
    FOREIGN KEY (board_id, column_id) REFERENCES board_columns (board_id, id) ON DELETE RESTRICT;
ALTER TABLE tasks DROP COLUMN status;

CREATE INDEX tasks_board_idx ON tasks (board_id, number);
