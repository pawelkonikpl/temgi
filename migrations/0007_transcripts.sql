-- Huddle transcripts: text per speaker and chunk, a Markdown summary, and pins to tasks.
-- Audio is never stored.

CREATE TABLE transcripts (
    id            UUID PRIMARY KEY,
    channel_id    UUID NOT NULL REFERENCES channels(id),
    started_by    TEXT NOT NULL,
    started_by_id TEXT NOT NULL,
    started_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    ended_at      TIMESTAMPTZ,
    status        TEXT NOT NULL DEFAULT 'recording'
        CHECK (status IN ('recording', 'processing', 'done', 'summary_failed')),
    summary       TEXT
);
-- At most one transcript records in a channel at a time.
CREATE UNIQUE INDEX transcripts_one_recording ON transcripts (channel_id) WHERE status = 'recording';
CREATE INDEX transcripts_channel_idx ON transcripts (channel_id, started_at DESC);

CREATE TABLE transcript_segments (
    id            UUID PRIMARY KEY,
    seq           BIGSERIAL UNIQUE NOT NULL,
    transcript_id UUID NOT NULL REFERENCES transcripts(id) ON DELETE CASCADE,
    author        TEXT NOT NULL,
    author_id     TEXT NOT NULL,
    started_at    TIMESTAMPTZ NOT NULL,
    text          TEXT NOT NULL
);
CREATE INDEX transcript_segments_idx ON transcript_segments (transcript_id, started_at, seq);

CREATE TABLE task_transcripts (
    task_id       UUID NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    transcript_id UUID NOT NULL REFERENCES transcripts(id) ON DELETE CASCADE,
    pinned_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (task_id, transcript_id)
);
