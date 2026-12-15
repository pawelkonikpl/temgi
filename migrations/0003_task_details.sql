-- Acceptance criteria and comments shown on the ticket detail view.

CREATE TABLE task_criteria (
    id         UUID PRIMARY KEY,
    seq        BIGSERIAL UNIQUE NOT NULL,
    task_id    UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    text       TEXT NOT NULL,
    done       BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX task_criteria_task_idx ON task_criteria (task_id, seq);

CREATE TABLE task_comments (
    id         UUID PRIMARY KEY,
    seq        BIGSERIAL UNIQUE NOT NULL,
    task_id    UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    author     TEXT NOT NULL,
    body       TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX task_comments_task_idx ON task_comments (task_id, seq);
