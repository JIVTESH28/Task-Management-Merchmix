//! Task history queries. Changes are found by comparing tasks with a snapshot taken before.

use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use crate::models::history::TaskEvent;

/// Tasks as they were before a change, as a JSON list of rows.
pub struct Snapshot(String);

impl Snapshot {
    /// Returns the rows as JSON text.
    pub(super) fn as_json(&self) -> &str {
        &self.0
    }
}

/// Records that the user created the task.
pub async fn record_created(db: impl PgExecutor<'_>, actor_id: Uuid, task_id: Uuid) -> Result<()> {
    sqlx::query("INSERT INTO task_events (task_id, actor_id, kind) VALUES ($1, $2, 'created')")
        .bind(task_id)
        .bind(actor_id)
        .execute(db)
        .await?;
    Ok(())
}

/// Locks the tasks and returns them as they are now, for a later `record_changes`.
pub async fn snapshot(db: impl PgExecutor<'_>, task_ids: &[Uuid]) -> Result<Snapshot> {
    sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]')::text
         FROM (SELECT * FROM tasks WHERE id = ANY($1) ORDER BY id FOR NO KEY UPDATE) t",
    )
    .bind(task_ids)
    .fetch_one(db)
    .await
    .map(Snapshot)
}

/// Records every difference between the snapshot and the tasks as they are now.
pub async fn record_changes(
    db: impl PgExecutor<'_>,
    actor_id: Uuid,
    before: &Snapshot,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO task_events (task_id, actor_id, kind, from_value, to_value, created_at)
         SELECT t.id, $1, change.kind::task_event_kind, change.from_value, change.to_value,
                clock_timestamp()
         FROM jsonb_populate_recordset(NULL::tasks, $2::jsonb) old
         JOIN tasks t ON t.id = old.id
         LEFT JOIN users old_user ON old_user.id = old.assigned_to_id
         LEFT JOIN users new_user ON new_user.id = t.assigned_to_id
         CROSS JOIN LATERAL (VALUES
             ('status', old.status <> t.status, old.status::text, t.status::text),
             ('priority', old.priority <> t.priority, old.priority::text, t.priority::text),
             ('assignee', old.assigned_to_id IS DISTINCT FROM t.assigned_to_id,
              old_user.full_name, new_user.full_name),
             ('dates', (old.start_date, old.due_date) IS DISTINCT FROM (t.start_date, t.due_date),
              CASE WHEN COALESCE(old.start_date, old.due_date) IS NOT NULL
                   THEN concat(COALESCE(old.start_date::text, 'none'), ' / ',
                               COALESCE(old.due_date::text, 'none')) END,
              CASE WHEN COALESCE(t.start_date, t.due_date) IS NOT NULL
                   THEN concat(COALESCE(t.start_date::text, 'none'), ' / ',
                               COALESCE(t.due_date::text, 'none')) END),
             ('details', (old.title, old.description, old.parent_id)
                         IS DISTINCT FROM (t.title, t.description, t.parent_id), NULL, NULL)
         ) AS change (kind, changed, from_value, to_value)
         WHERE change.changed",
    )
    .bind(actor_id)
    .bind(before.as_json())
    .execute(db)
    .await?;
    Ok(())
}

/// Returns a task's newest changes, up to the limit.
pub async fn of_task(db: impl PgExecutor<'_>, task_id: Uuid, limit: i64) -> Result<Vec<TaskEvent>> {
    sqlx::query_as(
        "SELECT e.id, e.kind, e.from_value, e.to_value, u.full_name AS actor_name, e.created_at
         FROM task_events e
         LEFT JOIN users u ON u.id = e.actor_id
         WHERE e.task_id = $1
         ORDER BY e.created_at DESC, e.id
         LIMIT $2",
    )
    .bind(task_id)
    .bind(limit)
    .fetch_all(db)
    .await
}
