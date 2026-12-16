-- Priority (low / medium / high / urgent, default medium) and free-form labels on tasks.

ALTER TABLE tasks
    ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium'
        CHECK (priority IN ('low', 'medium', 'high', 'urgent')),
    ADD COLUMN labels TEXT[] NOT NULL DEFAULT '{}'
        CHECK (cardinality(labels) <= 10);

CREATE INDEX tasks_labels_idx ON tasks USING GIN (labels);
