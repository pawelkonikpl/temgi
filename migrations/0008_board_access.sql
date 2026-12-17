-- Who may open a board: everyone signed in, or only the Keycloak groups and users listed.
-- Existing boards stay open to everyone; admins narrow them down in the admin panel.

ALTER TABLE boards ADD COLUMN access TEXT NOT NULL DEFAULT 'everyone'
    CONSTRAINT boards_access_check CHECK (access IN ('everyone', 'restricted'));

CREATE TABLE board_access_rules (
    board_id UUID NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    -- 'group': a full Keycloak group path (/developers); 'user': a Keycloak user id (sub).
    kind     TEXT NOT NULL CONSTRAINT board_access_rules_kind_check CHECK (kind IN ('group', 'user')),
    value    TEXT NOT NULL,
    -- Display text for user rules (the username); never used for matching.
    label    TEXT,
    position INT NOT NULL,
    PRIMARY KEY (board_id, kind, value)
);
