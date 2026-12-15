CREATE TABLE tasks (
    id          UUID PRIMARY KEY,
    number      BIGSERIAL UNIQUE NOT NULL,
    title       TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL DEFAULT 'todo'
                CHECK (status IN ('todo', 'in_progress', 'done')),
    assignee    TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE channels (
    id         UUID PRIMARY KEY,
    name       TEXT UNIQUE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE messages (
    id         UUID PRIMARY KEY,
    seq        BIGSERIAL UNIQUE NOT NULL,
    channel_id UUID NOT NULL REFERENCES channels(id),
    parent_id  UUID REFERENCES messages(id),
    author     TEXT NOT NULL,
    body       TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX messages_channel_idx ON messages (channel_id, seq);
CREATE INDEX messages_parent_idx ON messages (parent_id, seq);

CREATE TABLE task_pins (
    seq        BIGSERIAL UNIQUE NOT NULL,
    task_id    UUID NOT NULL REFERENCES tasks(id),
    message_id UUID NOT NULL REFERENCES messages(id),
    pinned_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (task_id, message_id)
);
