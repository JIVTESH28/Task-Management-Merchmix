CREATE TYPE status_category AS ENUM ('todo', 'active', 'done');

CREATE TABLE statuses (
    key      TEXT PRIMARY KEY CHECK (key ~ '^[a-z0-9_]{1,50}$'),
    name     TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 40),
    category status_category NOT NULL,
    position INTEGER NOT NULL,
    built_in BOOLEAN NOT NULL DEFAULT false
);
CREATE UNIQUE INDEX statuses_name_idx ON statuses (lower(name));

INSERT INTO statuses (key, name, category, position, built_in) VALUES
    ('todo', 'To do', 'todo', 1, true),
    ('in_progress', 'In progress', 'active', 2, true),
    ('in_review', 'In review', 'active', 3, true),
    ('done', 'Done', 'done', 4, true);

-- Changing the type also rebuilds the board index, which contains the column.
ALTER TABLE tasks ALTER COLUMN status DROP DEFAULT;
ALTER TABLE tasks ALTER COLUMN status TYPE TEXT USING status::text;
ALTER TABLE tasks
    ALTER COLUMN status SET DEFAULT 'todo',
    ADD CONSTRAINT tasks_status_fkey FOREIGN KEY (status) REFERENCES statuses (key);
DROP TYPE task_status;

-- Deleting a status looks for tasks that use it.
CREATE INDEX tasks_status_idx ON tasks (status);
