ALTER TYPE task_status ADD VALUE IF NOT EXISTS 'in_review' BEFORE 'done';

CREATE TYPE task_link_kind AS ENUM ('blocks', 'relates_to', 'duplicates');

CREATE TABLE teams (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name          TEXT NOT NULL UNIQUE CHECK (char_length(name) BETWEEN 1 AND 100),
    created_by_id UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE team_members (
    team_id   UUID NOT NULL REFERENCES teams (id) ON DELETE CASCADE,
    user_id   UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (team_id, user_id)
);
CREATE INDEX team_members_user_idx ON team_members (user_id);

CREATE TABLE boards (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    team_id       UUID NOT NULL REFERENCES teams (id) ON DELETE CASCADE,
    name          TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
    created_by_id UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (team_id, name)
);

-- Tasks created without a board go to this board.
INSERT INTO teams (id, name) VALUES ('00000000-0000-0000-0000-000000000001', 'General');
INSERT INTO boards (id, team_id, name)
VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'General');
INSERT INTO team_members (team_id, user_id)
SELECT '00000000-0000-0000-0000-000000000001', id FROM users;

ALTER TABLE tasks
    ADD COLUMN board_id UUID NOT NULL DEFAULT '00000000-0000-0000-0000-000000000001' REFERENCES boards (id),
    ADD COLUMN parent_id UUID REFERENCES tasks (id) ON DELETE CASCADE,
    ADD COLUMN start_date DATE,
    ADD COLUMN due_date DATE,
    ADD COLUMN completed_at TIMESTAMPTZ,
    ADD COLUMN position DOUBLE PRECISION NOT NULL DEFAULT extract(epoch FROM clock_timestamp()),
    ADD CONSTRAINT tasks_dates_check CHECK (due_date >= start_date),
    ADD CONSTRAINT tasks_parent_check CHECK (parent_id <> id);
UPDATE tasks SET completed_at = updated_at WHERE status = 'done';
CREATE INDEX tasks_board_idx ON tasks (board_id, status, position, id);
CREATE INDEX tasks_parent_idx ON tasks (parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX tasks_open_due_idx ON tasks (due_date) WHERE completed_at IS NULL;

CREATE TABLE task_links (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source_id     UUID NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    target_id     UUID NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    kind          task_link_kind NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (source_id <> target_id),
    UNIQUE (source_id, target_id, kind)
);
CREATE INDEX task_links_target_idx ON task_links (target_id);

CREATE TABLE invites (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT NOT NULL CHECK (email = lower(email) AND char_length(email) <= 254),
    full_name     TEXT NOT NULL CHECK (char_length(full_name) BETWEEN 1 AND 200),
    role          user_role NOT NULL,
    team_ids      UUID[] NOT NULL DEFAULT '{}',
    token_hash    BYTEA NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    created_by_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    expires_at    TIMESTAMPTZ NOT NULL,
    accepted_at   TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX invites_pending_email_idx ON invites (email) WHERE accepted_at IS NULL;
