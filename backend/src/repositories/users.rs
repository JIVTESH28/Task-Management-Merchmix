//! User queries.

use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use crate::models::user::{Credentials, SeedUser, User};

/// Locks the user's row until the transaction ends and returns the user, if any.
pub async fn lock(db: impl PgExecutor<'_>, id: Uuid) -> Result<Option<User>> {
    sqlx::query_as("SELECT id, full_name, email, role FROM users WHERE id = $1 FOR NO KEY UPDATE")
        .bind(id)
        .fetch_optional(db)
        .await
}

/// Returns the user with this normalised email, if any.
pub async fn find_by_email(db: impl PgExecutor<'_>, email: &str) -> Result<Option<User>> {
    sqlx::query_as("SELECT id, full_name, email, role FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(db)
        .await
}

/// Returns the user and password hash for this normalised email, if any.
pub async fn find_credentials(db: impl PgExecutor<'_>, email: &str) -> Result<Option<Credentials>> {
    sqlx::query_as("SELECT id, full_name, email, role, hashed_password FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(db)
        .await
}

/// Returns every user, ordered by name.
pub async fn list(db: impl PgExecutor<'_>) -> Result<Vec<User>> {
    sqlx::query_as("SELECT id, full_name, email, role FROM users ORDER BY full_name, id")
        .fetch_all(db)
        .await
}

/// Creates the user, or refreshes the one with the same email. Returns the stored user.
pub async fn upsert(db: impl PgExecutor<'_>, user: &SeedUser<'_>) -> Result<User> {
    sqlx::query_as(
        "INSERT INTO users (full_name, email, hashed_password, role)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (email) DO UPDATE
         SET full_name = EXCLUDED.full_name,
             hashed_password = EXCLUDED.hashed_password,
             role = EXCLUDED.role,
             updated_at = now()
         RETURNING id, full_name, email, role",
    )
    .bind(user.full_name)
    .bind(user.email)
    .bind(&user.hashed_password)
    .bind(user.role)
    .fetch_one(db)
    .await
}

/// Adds the users to the General team. Existing members stay as they are.
pub async fn join_general_team(db: impl PgExecutor<'_>, user_ids: &[Uuid]) -> Result<()> {
    sqlx::query(
        "INSERT INTO team_members (team_id, user_id)
         SELECT '00000000-0000-0000-0000-000000000001', unnest($1::uuid[])
         ON CONFLICT DO NOTHING",
    )
    .bind(user_ids)
    .execute(db)
    .await?;
    Ok(())
}
