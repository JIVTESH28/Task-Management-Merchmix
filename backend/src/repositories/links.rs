//! Task link queries.

use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use crate::models::link::{LinkKind, LinkRow};

/// Links the tasks and returns the new ID, or None if the pair already has this kind of link.
///
/// The direction does not matter for that check.
pub async fn create(
    db: impl PgExecutor<'_>,
    source_id: Uuid,
    target_id: Uuid,
    kind: LinkKind,
) -> Result<Option<Uuid>> {
    sqlx::query_scalar(
        "INSERT INTO task_links (source_id, target_id, kind)
         SELECT $1, $2, $3
         WHERE NOT EXISTS (
             SELECT 1 FROM task_links WHERE source_id = $2 AND target_id = $1 AND kind = $3)
         ON CONFLICT DO NOTHING
         RETURNING id",
    )
    .bind(source_id)
    .bind(target_id)
    .bind(kind)
    .fetch_optional(db)
    .await
}

/// Returns a task's links in both directions, oldest first.
///
/// `scope` drops links to tasks not assigned to that user.
pub async fn of_task(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    task_id: Uuid,
) -> Result<Vec<LinkRow>> {
    sqlx::query_as(
        "SELECT l.id AS link_id, l.kind, l.source_id = $2 AS from_source,
                t.id, t.title, t.status, u.full_name AS assigned_to_name, t.due_date
         FROM task_links l
         JOIN tasks t ON t.id = CASE WHEN l.source_id = $2 THEN l.target_id ELSE l.source_id END
         LEFT JOIN users u ON u.id = t.assigned_to_id
         WHERE (l.source_id = $2 OR l.target_id = $2)
           AND ($1::uuid IS NULL OR t.assigned_to_id = $1)
         ORDER BY l.created_at, l.id",
    )
    .bind(scope)
    .bind(task_id)
    .fetch_all(db)
    .await
}

/// Deletes the link if it touches the task. Reports whether it did.
pub async fn delete(db: impl PgExecutor<'_>, task_id: Uuid, link_id: Uuid) -> Result<bool> {
    let result =
        sqlx::query("DELETE FROM task_links WHERE id = $2 AND (source_id = $1 OR target_id = $1)")
            .bind(task_id)
            .bind(link_id)
            .execute(db)
            .await?;
    Ok(result.rows_affected() > 0)
}
