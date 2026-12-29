//! Time entry queries. A timer counts as finished after 12 hours, even before it is stopped.

use chrono::NaiveDate;
use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use super::history::Snapshot;
use crate::models::time_entry::TimeEntry;

/// Values for time logged by hand.
pub struct NewEntry {
    pub task_id: Uuid,
    pub user_id: Uuid,
    pub work_date: NaiveDate,
    pub minutes: i32,
    pub note: String,
}

/// Minutes of entry `e` as of now: null only while its timer is under 12 hours old.
macro_rules! entry_minutes {
    () => {
        "COALESCE(e.minutes, CASE WHEN e.started_at <= now() - interval '12 hours' THEN 720 END)"
    };
}
pub(super) use entry_minutes;

/// Minutes to save when the timer of entry `e` stops now, from 1 minute to 12 hours.
macro_rules! stopped_minutes {
    () => {
        "LEAST(720, GREATEST(1,
             ceil(extract(epoch FROM clock_timestamp() - e.started_at) / 60)))::integer"
    };
}

/// Builds a query for full entries from a source named `e`.
macro_rules! select_entries {
    ($head:expr, $source:literal, $tail:expr) => {
        concat!(
            $head,
            " SELECT e.id, e.task_id, t.title AS task_title, u.full_name AS user_name, e.source,
                     e.work_date, e.started_at, ",
            entry_minutes!(),
            " AS minutes, e.note, e.created_at
              FROM ",
            $source,
            " JOIN tasks t ON t.id = e.task_id
              JOIN users u ON u.id = e.user_id ",
            $tail
        )
    };
}

/// Returns the user's running timer, if any.
pub async fn running(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<Option<TimeEntry>> {
    sqlx::query_as(select_entries!(
        "",
        "time_entries e",
        concat!("WHERE e.user_id = $1 AND ", entry_minutes!(), " IS NULL")
    ))
    .bind(user_id)
    .fetch_optional(db)
    .await
}

/// Locks the task against reassignment and reports whether it exists in the scope.
pub async fn lock_task(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    task_id: Uuid,
) -> Result<bool> {
    // Assignment takes FOR NO KEY UPDATE on the task, which conflicts with FOR SHARE.
    let row = sqlx::query(
        "SELECT 1 FROM tasks
         WHERE id = $2 AND ($1::uuid IS NULL OR assigned_to_id = $1) FOR SHARE",
    )
    .bind(scope)
    .bind(task_id)
    .fetch_optional(db)
    .await?;
    Ok(row.is_some())
}

/// Saves the user's timer if it runs on another task or is over 12 hours old.
pub async fn stop_others(db: impl PgExecutor<'_>, user_id: Uuid, task_id: Uuid) -> Result<()> {
    sqlx::query(concat!(
        "UPDATE time_entries e SET minutes = ",
        stopped_minutes!(),
        " WHERE e.user_id = $1 AND e.minutes IS NULL
           AND (e.task_id <> $2 OR e.started_at <= now() - interval '12 hours')"
    ))
    .bind(user_id)
    .bind(task_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Starts a timer. Does nothing when the user already has one running.
pub async fn start(db: impl PgExecutor<'_>, user_id: Uuid, task_id: Uuid) -> Result<()> {
    sqlx::query(
        "INSERT INTO time_entries (task_id, user_id, source, work_date, started_at)
         VALUES ($2, $1, 'timer', (now() AT TIME ZONE 'UTC')::date, now())
         ON CONFLICT (user_id) WHERE minutes IS NULL DO NOTHING",
    )
    .bind(user_id)
    .bind(task_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Saves the user's timer and returns it. A note of None keeps the stored one.
pub async fn stop(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    note: Option<&str>,
) -> Result<Option<TimeEntry>> {
    sqlx::query_as(select_entries!(
        concat!(
            "WITH stopped AS (
                 UPDATE time_entries e SET note = COALESCE($2, e.note), minutes = ",
            stopped_minutes!(),
            " WHERE e.user_id = $1 AND e.minutes IS NULL
                 RETURNING e.*
             )"
        ),
        "stopped e",
        ""
    ))
    .bind(user_id)
    .bind(note)
    .fetch_optional(db)
    .await
}

/// Saves the timers of previous assignees who no longer have the task.
pub async fn stop_lost(db: impl PgExecutor<'_>, before: &Snapshot) -> Result<()> {
    sqlx::query(concat!(
        "UPDATE time_entries e SET minutes = ",
        stopped_minutes!(),
        " FROM jsonb_populate_recordset(NULL::tasks, $1::jsonb) old
          JOIN tasks t ON t.id = old.id
          WHERE e.task_id = old.id AND e.user_id = old.assigned_to_id AND e.minutes IS NULL
            AND t.assigned_to_id IS DISTINCT FROM old.assigned_to_id"
    ))
    .bind(before.as_json())
    .execute(db)
    .await?;
    Ok(())
}

/// Stores time logged by hand and returns it.
pub async fn create(db: impl PgExecutor<'_>, entry: &NewEntry) -> Result<TimeEntry> {
    sqlx::query_as(select_entries!(
        "WITH created AS (
             INSERT INTO time_entries (task_id, user_id, source, work_date, minutes, note)
             VALUES ($1, $2, 'manual', $3, $4, $5)
             RETURNING *
         )",
        "created e",
        ""
    ))
    .bind(entry.task_id)
    .bind(entry.user_id)
    .bind(entry.work_date)
    .bind(entry.minutes)
    .bind(&entry.note)
    .fetch_one(db)
    .await
}

/// Returns a task's entries, newest first. With `user_id`, only that person's.
pub async fn of_task(
    db: impl PgExecutor<'_>,
    task_id: Uuid,
    user_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<TimeEntry>> {
    sqlx::query_as(select_entries!(
        "",
        "time_entries e",
        "WHERE e.task_id = $1 AND ($2::uuid IS NULL OR e.user_id = $2)
         ORDER BY e.work_date DESC, e.created_at DESC, e.id
         LIMIT $3"
    ))
    .bind(task_id)
    .bind(user_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Adds up a task's finished entries. With `user_id`, only that person's.
pub async fn total_minutes(
    db: impl PgExecutor<'_>,
    task_id: Uuid,
    user_id: Option<Uuid>,
) -> Result<i64> {
    sqlx::query_scalar(concat!(
        "SELECT COALESCE(sum(",
        entry_minutes!(),
        "), 0) FROM time_entries e
         WHERE e.task_id = $1 AND ($2::uuid IS NULL OR e.user_id = $2)"
    ))
    .bind(task_id)
    .bind(user_id)
    .fetch_one(db)
    .await
}

/// Deletes an entry. With `owner_id`, only that person's. Reports whether it did.
pub async fn delete(db: impl PgExecutor<'_>, id: Uuid, owner_id: Option<Uuid>) -> Result<bool> {
    let result = sqlx::query(
        "DELETE FROM time_entries WHERE id = $1 AND ($2::uuid IS NULL OR user_id = $2)",
    )
    .bind(id)
    .bind(owner_id)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}
