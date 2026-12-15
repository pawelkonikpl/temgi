-- Sprints belong to a board; a task can sit in one sprint of its own board.

CREATE TABLE sprints (
    id         UUID PRIMARY KEY,
    board_id   UUID NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    start_date DATE NOT NULL,
    end_date   DATE NOT NULL,
    state      TEXT NOT NULL DEFAULT 'planned',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT sprints_state_check CHECK (state IN ('planned', 'active', 'closed')),
    CONSTRAINT sprints_dates_check CHECK (end_date >= start_date),
    UNIQUE (board_id, id)
);

-- At most one active sprint per board.
CREATE UNIQUE INDEX sprints_one_active_idx ON sprints (board_id) WHERE state = 'active';

ALTER TABLE tasks ADD COLUMN sprint_id UUID;
-- The sprint must belong to the task's board. MATCH SIMPLE skips the check when sprint_id is NULL.
ALTER TABLE tasks ADD CONSTRAINT tasks_sprint_fk
    FOREIGN KEY (board_id, sprint_id) REFERENCES sprints (board_id, id);

CREATE INDEX tasks_sprint_idx ON tasks (sprint_id) WHERE sprint_id IS NOT NULL;
