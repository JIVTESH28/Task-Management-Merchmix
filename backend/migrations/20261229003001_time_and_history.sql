CREATE TYPE time_source AS ENUM ('timer', 'manual');
CREATE TYPE task_event_kind AS ENUM ('created', 'status', 'priority', 'assignee', 'dates', 'details');

CREATE TABLE time_entries (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    task_id    UUID NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    source     time_source NOT NULL,
    work_date  DATE NOT NULL,
    started_at TIMESTAMPTZ,
    -- NULL while the timer is running.
    minutes    INTEGER CHECK (minutes BETWEEN 1 AND 1440),
    note       TEXT NOT NULL DEFAULT '' CHECK (char_length(note) <= 500),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (source = 'timer' OR minutes IS NOT NULL),
    CHECK (source = 'manual' OR started_at IS NOT NULL)
);
CREATE UNIQUE INDEX time_entries_running_idx ON time_entries (user_id) WHERE minutes IS NULL;
CREATE INDEX time_entries_task_idx ON time_entries (task_id, work_date DESC);
CREATE INDEX time_entries_user_idx ON time_entries (user_id, work_date);
CREATE INDEX time_entries_date_idx ON time_entries (work_date);

CREATE TABLE task_events (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    task_id    UUID NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    actor_id   UUID REFERENCES users (id) ON DELETE SET NULL,
    kind       task_event_kind NOT NULL,
    from_value TEXT,
    to_value   TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX task_events_task_idx ON task_events (task_id, created_at DESC, id);
CREATE INDEX task_events_date_idx ON task_events (created_at);

CREATE INDEX tasks_completed_idx ON tasks (completed_at DESC, id) WHERE completed_at IS NOT NULL;
CREATE INDEX tasks_start_idx ON tasks (start_date) WHERE start_date IS NOT NULL;
