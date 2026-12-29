CREATE TYPE user_role AS ENUM ('admin', 'staff');
CREATE TYPE task_status AS ENUM ('todo', 'in_progress', 'done');
CREATE TYPE task_priority AS ENUM ('low', 'medium', 'high');

CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    full_name       TEXT NOT NULL CHECK (char_length(full_name) BETWEEN 1 AND 200),
    email           TEXT NOT NULL UNIQUE CHECK (email = lower(email) AND char_length(email) <= 254),
    hashed_password TEXT NOT NULL,
    role            user_role NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE tasks (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title          TEXT NOT NULL CHECK (char_length(title) BETWEEN 1 AND 200),
    description    TEXT NOT NULL DEFAULT '' CHECK (char_length(description) <= 5000),
    status         task_status NOT NULL DEFAULT 'todo',
    priority       task_priority NOT NULL DEFAULT 'medium',
    created_by_id  UUID NOT NULL REFERENCES users (id),
    assigned_to_id UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX tasks_created_idx ON tasks (created_at DESC, id);
CREATE INDEX tasks_assignee_idx ON tasks (assigned_to_id, created_at DESC, id);

CREATE TABLE login_challenges (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    code_hash   BYTEA NOT NULL CHECK (octet_length(code_hash) = 32),
    attempts    INTEGER NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    expires_at  TIMESTAMPTZ NOT NULL,
    consumed_at TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX login_challenges_user_idx ON login_challenges (user_id);

CREATE TABLE email_logs (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    login_challenge_id UUID NOT NULL REFERENCES login_challenges (id) ON DELETE CASCADE,
    to_email           TEXT NOT NULL,
    subject            TEXT NOT NULL,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX email_logs_created_idx ON email_logs (created_at DESC, id);
CREATE INDEX email_logs_recipient_idx ON email_logs (to_email, created_at DESC, id);
CREATE INDEX email_logs_challenge_idx ON email_logs (login_challenge_id);

CREATE TABLE notifications (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    task_id    UUID NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    message    TEXT NOT NULL,
    read_at    TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX notifications_user_idx ON notifications (user_id, created_at DESC, id);
CREATE INDEX notifications_unread_idx ON notifications (user_id) WHERE read_at IS NULL;
CREATE INDEX notifications_task_idx ON notifications (task_id);
