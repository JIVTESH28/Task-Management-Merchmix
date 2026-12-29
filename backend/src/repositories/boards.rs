//! Board queries.

use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use crate::models::board::Board;

/// Board for tasks created without one. The migration creates it.
pub const GENERAL_BOARD_ID: Uuid = Uuid::from_u128(1);

/// Returns boards by team and board name. `member` limits them to that user's teams.
pub async fn list(
    db: impl PgExecutor<'_>,
    team_id: Option<Uuid>,
    member: Option<Uuid>,
) -> Result<Vec<Board>> {
    sqlx::query_as(
        "SELECT b.id, b.team_id, t.name AS team_name, b.name
         FROM boards b
         JOIN teams t ON t.id = b.team_id
         WHERE ($1::uuid IS NULL OR b.team_id = $1)
           AND ($2::uuid IS NULL OR EXISTS (
               SELECT 1 FROM team_members m WHERE m.team_id = b.team_id AND m.user_id = $2))
         ORDER BY t.name, b.name",
    )
    .bind(team_id)
    .bind(member)
    .fetch_all(db)
    .await
}

/// Returns the board, if any. `member` hides boards outside that user's teams.
pub async fn find(
    db: impl PgExecutor<'_>,
    id: Uuid,
    member: Option<Uuid>,
) -> Result<Option<Board>> {
    sqlx::query_as(
        "SELECT b.id, b.team_id, t.name AS team_name, b.name
         FROM boards b
         JOIN teams t ON t.id = b.team_id
         WHERE b.id = $1
           AND ($2::uuid IS NULL OR EXISTS (
               SELECT 1 FROM team_members m WHERE m.team_id = b.team_id AND m.user_id = $2))",
    )
    .bind(id)
    .bind(member)
    .fetch_optional(db)
    .await
}

/// Stores a board and returns it.
pub async fn create(
    db: impl PgExecutor<'_>,
    team_id: Uuid,
    name: &str,
    created_by_id: Uuid,
) -> Result<Board> {
    sqlx::query_as(
        "WITH board AS (
             INSERT INTO boards (team_id, name, created_by_id)
             VALUES ($1, $2, $3)
             RETURNING id, team_id, name
         )
         SELECT board.id, board.team_id, t.name AS team_name, board.name
         FROM board
         JOIN teams t ON t.id = board.team_id",
    )
    .bind(team_id)
    .bind(name)
    .bind(created_by_id)
    .fetch_one(db)
    .await
}

/// Locks the board until the transaction ends. Serialises changes to its task hierarchy.
pub async fn lock_hierarchy(db: impl PgExecutor<'_>, id: Uuid) -> Result<()> {
    // This lock mode lets other transactions keep adding tasks to the board.
    sqlx::query("SELECT 1 FROM boards WHERE id = $1 FOR NO KEY UPDATE")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

/// Reports whether the user belongs to the team of every task's board.
///
/// The memberships stay locked, so they cannot be removed before the transaction ends.
pub async fn lock_memberships(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    task_ids: &[Uuid],
) -> Result<bool> {
    sqlx::query_scalar(
        "WITH needed AS (
             SELECT DISTINCT b.team_id
             FROM tasks t
             JOIN boards b ON b.id = t.board_id
             WHERE t.id = ANY($2)
         ), held AS (
             SELECT m.team_id
             FROM team_members m
             WHERE m.user_id = $1 AND m.team_id IN (SELECT team_id FROM needed)
             FOR KEY SHARE
         )
         SELECT (SELECT count(*) FROM needed) = (SELECT count(*) FROM held)",
    )
    .bind(user_id)
    .bind(task_ids)
    .fetch_one(db)
    .await
}
