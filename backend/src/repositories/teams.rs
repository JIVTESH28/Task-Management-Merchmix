//! Team and membership queries.

use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use crate::models::{teams::Team, user::User};

/// Returns teams by name with their sizes. With `member_id`, only that user's teams.
pub async fn list(db: impl PgExecutor<'_>, member_id: Option<Uuid>) -> Result<Vec<Team>> {
    sqlx::query_as(
        "SELECT t.id, t.name,
                (SELECT count(*) FROM team_members m WHERE m.team_id = t.id) AS member_count
         FROM teams t
         WHERE $1::uuid IS NULL
            OR t.id IN (SELECT team_id FROM team_members WHERE user_id = $1)
         ORDER BY t.name, t.id",
    )
    .bind(member_id)
    .fetch_all(db)
    .await
}

/// Creates a team with its creator as the only member.
pub async fn create(db: impl PgExecutor<'_>, name: &str, creator_id: Uuid) -> Result<Team> {
    sqlx::query_as(
        "WITH team AS (
             INSERT INTO teams (name, created_by_id) VALUES ($1, $2) RETURNING id, name
         ), member AS (
             INSERT INTO team_members (team_id, user_id) SELECT id, $2 FROM team
         )
         SELECT id, name, 1::bigint AS member_count FROM team",
    )
    .bind(name)
    .bind(creator_id)
    .fetch_one(db)
    .await
}

/// Reports whether the team exists. With `member_id`, that user must also belong to it.
pub async fn is_visible(
    db: impl PgExecutor<'_>,
    team_id: Uuid,
    member_id: Option<Uuid>,
) -> Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM teams t
             WHERE t.id = $1
               AND ($2::uuid IS NULL OR EXISTS (
                   SELECT 1 FROM team_members m WHERE m.team_id = t.id AND m.user_id = $2
               ))
         )",
    )
    .bind(team_id)
    .bind(member_id)
    .fetch_one(db)
    .await
}

/// Counts how many of the IDs are existing teams.
pub async fn count_existing(db: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<i64> {
    sqlx::query_scalar("SELECT count(*) FROM teams WHERE id = ANY($1)")
        .bind(ids)
        .fetch_one(db)
        .await
}

/// Returns the team's members, ordered by name.
pub async fn members(db: impl PgExecutor<'_>, team_id: Uuid) -> Result<Vec<User>> {
    sqlx::query_as(
        "SELECT u.id, u.full_name, u.email, u.role
         FROM team_members m
         JOIN users u ON u.id = m.user_id
         WHERE m.team_id = $1
         ORDER BY u.full_name, u.id",
    )
    .bind(team_id)
    .fetch_all(db)
    .await
}

/// Adds the users to the team and skips those already in it. An unknown ID breaks a foreign key.
pub async fn add_members(db: impl PgExecutor<'_>, team_id: Uuid, user_ids: &[Uuid]) -> Result<()> {
    // A fixed insert order stops two overlapping calls from deadlocking.
    sqlx::query(
        "INSERT INTO team_members (team_id, user_id)
         SELECT $1, user_id FROM unnest($2::uuid[]) AS user_id ORDER BY user_id
         ON CONFLICT DO NOTHING",
    )
    .bind(team_id)
    .bind(user_ids)
    .execute(db)
    .await?;
    Ok(())
}

/// Adds a user to those of the teams that still exist.
pub async fn join_existing(
    db: impl PgExecutor<'_>,
    team_ids: &[Uuid],
    user_id: Uuid,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO team_members (team_id, user_id)
         SELECT id, $2 FROM teams WHERE id = ANY($1) ORDER BY id FOR KEY SHARE",
    )
    .bind(team_ids)
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Locks the membership row for removal. Returns false if the user is not in the team.
pub async fn lock_member(db: impl PgExecutor<'_>, team_id: Uuid, user_id: Uuid) -> Result<bool> {
    // Assignment takes FOR SHARE or FOR KEY SHARE on this row, and either one waits for this lock.
    let row =
        sqlx::query("SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2 FOR UPDATE")
            .bind(team_id)
            .bind(user_id)
            .fetch_optional(db)
            .await?;
    Ok(row.is_some())
}

/// Reports whether the user has unfinished tasks on the team's boards.
pub async fn has_open_tasks(db: impl PgExecutor<'_>, team_id: Uuid, user_id: Uuid) -> Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM tasks t
             JOIN boards b ON b.id = t.board_id
             JOIN statuses s ON s.key = t.status
             WHERE b.team_id = $1 AND t.assigned_to_id = $2 AND s.category <> 'done'
         )",
    )
    .bind(team_id)
    .bind(user_id)
    .fetch_one(db)
    .await
}

/// Takes the user out of the team.
pub async fn remove_member(db: impl PgExecutor<'_>, team_id: Uuid, user_id: Uuid) -> Result<()> {
    sqlx::query("DELETE FROM team_members WHERE team_id = $1 AND user_id = $2")
        .bind(team_id)
        .bind(user_id)
        .execute(db)
        .await?;
    Ok(())
}
