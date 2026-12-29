//! Task status queries.

use sqlx::{Error, PgExecutor, Result};

use crate::models::status::{Status, StatusCategory, StatusKey};

/// Makes other status changes wait until the transaction ends. Task changes carry on.
pub async fn lock_all(db: impl PgExecutor<'_>) -> Result<()> {
    sqlx::query("LOCK TABLE statuses IN SHARE ROW EXCLUSIVE MODE")
        .execute(db)
        .await?;
    Ok(())
}

/// Returns every status in board order.
pub async fn list(db: impl PgExecutor<'_>) -> Result<Vec<Status>> {
    sqlx::query_as(
        "SELECT key, name, category, position, built_in FROM statuses ORDER BY position, key",
    )
    .fetch_all(db)
    .await
}

/// Stores a new status. Its position is set by `reorder`.
pub async fn create(
    db: impl PgExecutor<'_>,
    key: &StatusKey,
    name: &str,
    category: StatusCategory,
) -> Result<()> {
    sqlx::query("INSERT INTO statuses (key, name, category, position) VALUES ($1, $2, $3, 0)")
        .bind(key)
        .bind(name)
        .bind(category)
        .execute(db)
        .await?;
    Ok(())
}

/// Changes the name of a status.
pub async fn rename(db: impl PgExecutor<'_>, key: &StatusKey, name: &str) -> Result<()> {
    sqlx::query("UPDATE statuses SET name = $2 WHERE key = $1")
        .bind(key)
        .bind(name)
        .execute(db)
        .await?;
    Ok(())
}

/// Numbers the statuses from 1 in the given order.
pub async fn reorder(db: impl PgExecutor<'_>, keys: &[StatusKey]) -> Result<()> {
    sqlx::query(
        "UPDATE statuses s SET position = o.position
         FROM unnest($1::text[]) WITH ORDINALITY AS o (key, position)
         WHERE s.key = o.key AND s.position <> o.position",
    )
    .bind(keys)
    .execute(db)
    .await?;
    Ok(())
}

/// Deletes a status. Returns false, and ends the transaction, when a task uses it.
pub async fn delete(db: impl PgExecutor<'_>, key: &StatusKey) -> Result<bool> {
    let result = sqlx::query("DELETE FROM statuses WHERE key = $1")
        .bind(key)
        .execute(db)
        .await;
    match result {
        Ok(_) => Ok(true),
        Err(Error::Database(error)) if error.constraint() == Some("tasks_status_fkey") => Ok(false),
        Err(error) => Err(error),
    }
}
