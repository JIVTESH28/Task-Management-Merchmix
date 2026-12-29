//! Order of tasks inside a board column. A column is one status on one board.

use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use crate::models::task::TaskStatus;

/// Distance between neighbours after spreading, and between the last task and a new one.
pub const STEP: f64 = 1024.0;

/// One board column, seen without the task that is being moved.
#[derive(Clone, Copy)]
pub struct Column {
    pub board_id: Uuid,
    pub status: TaskStatus,
    pub moving_id: Uuid,
}

impl Column {
    /// Waits for other moves into this column, then holds it until the transaction ends.
    pub async fn lock(&self, db: impl PgExecutor<'_>) -> Result<()> {
        // An advisory lock also covers an empty column, which has no rows to lock.
        sqlx::query(
            "SELECT pg_advisory_xact_lock(
                 hashtextextended($1::uuid::text || $2::task_status::text, 0))",
        )
        .bind(self.board_id)
        .bind(self.status)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Returns a task's position if it is in this column. `scope` hides other users' tasks.
    pub async fn position_of(
        &self,
        db: impl PgExecutor<'_>,
        id: Uuid,
        scope: Option<Uuid>,
    ) -> Result<Option<f64>> {
        sqlx::query_scalar(
            "SELECT position FROM tasks
             WHERE id = $4 AND board_id = $1 AND status = $2 AND id <> $3
               AND ($5::uuid IS NULL OR assigned_to_id = $5)",
        )
        .bind(self.board_id)
        .bind(self.status)
        .bind(self.moving_id)
        .bind(id)
        .bind(scope)
        .fetch_optional(db)
        .await
    }

    /// Returns the position of the next task below the given one, if any.
    pub async fn below(&self, db: impl PgExecutor<'_>, at: (f64, Uuid)) -> Result<Option<f64>> {
        sqlx::query_scalar(
            "SELECT position FROM tasks
             WHERE board_id = $1 AND status = $2 AND id <> $3 AND (position, id) > ($4, $5)
             ORDER BY position, id
             LIMIT 1",
        )
        .bind(self.board_id)
        .bind(self.status)
        .bind(self.moving_id)
        .bind(at.0)
        .bind(at.1)
        .fetch_optional(db)
        .await
    }

    /// Returns the position of the next task above the given one, if any.
    pub async fn above(&self, db: impl PgExecutor<'_>, at: (f64, Uuid)) -> Result<Option<f64>> {
        sqlx::query_scalar(
            "SELECT position FROM tasks
             WHERE board_id = $1 AND status = $2 AND id <> $3 AND (position, id) < ($4, $5)
             ORDER BY position DESC, id DESC
             LIMIT 1",
        )
        .bind(self.board_id)
        .bind(self.status)
        .bind(self.moving_id)
        .bind(at.0)
        .bind(at.1)
        .fetch_optional(db)
        .await
    }

    /// Returns the position of the last task, if the column has any.
    pub async fn last(&self, db: impl PgExecutor<'_>) -> Result<Option<f64>> {
        sqlx::query_scalar(
            "SELECT max(position) FROM tasks WHERE board_id = $1 AND status = $2 AND id <> $3",
        )
        .bind(self.board_id)
        .bind(self.status)
        .bind(self.moving_id)
        .fetch_one(db)
        .await
    }

    /// Spreads the column's tasks evenly without changing their order.
    pub async fn spread(&self, db: impl PgExecutor<'_>) -> Result<()> {
        // The last position stays put, so a task added at the end meanwhile is still last.
        // Rows are locked in ID order, like assignments do, so the two cannot deadlock.
        sqlx::query(
            "WITH locked AS MATERIALIZED (
                 SELECT id, position FROM tasks
                 WHERE board_id = $1 AND status = $2
                 ORDER BY id
                 FOR NO KEY UPDATE
             ), spread AS (
                 SELECT id, max(position) OVER ()
                     - $3 * (row_number() OVER (ORDER BY position DESC, id DESC) - 1) AS position
                 FROM locked
             )
             UPDATE tasks t SET position = spread.position FROM spread WHERE t.id = spread.id",
        )
        .bind(self.board_id)
        .bind(self.status)
        .bind(STEP)
        .execute(db)
        .await?;
        Ok(())
    }
}
