//! Notification queries.

use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use crate::models::notification::Notification;

/// Creates one assignment message per task for the user.
pub async fn create_for_tasks(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    task_ids: &[Uuid],
) -> Result<()> {
    sqlx::query(
        "INSERT INTO notifications (user_id, task_id, message)
         SELECT $1, id, 'You were assigned \"' || title || '\".'
         FROM tasks
         WHERE id = ANY($2)",
    )
    .bind(user_id)
    .bind(task_ids)
    .execute(db)
    .await?;
    Ok(())
}

/// Returns the user's newest notifications, up to the limit.
pub async fn newest(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<Notification>> {
    sqlx::query_as(
        "SELECT id, message, task_id, read_at IS NOT NULL AS read, created_at
         FROM notifications
         WHERE user_id = $1
         ORDER BY created_at DESC, id
         LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Counts the user's unread notifications.
pub async fn count_unread(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<i64> {
    sqlx::query_scalar("SELECT count(*) FROM notifications WHERE user_id = $1 AND read_at IS NULL")
        .bind(user_id)
        .fetch_one(db)
        .await
}

/// Marks all of the user's unread notifications as read.
pub async fn mark_all_read(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<()> {
    sqlx::query("UPDATE notifications SET read_at = now() WHERE user_id = $1 AND read_at IS NULL")
        .bind(user_id)
        .execute(db)
        .await?;
    Ok(())
}
