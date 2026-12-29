//! Sign-in sessions and their refresh tokens. Only token hashes reach the database.

use sqlx::{FromRow, PgExecutor, Result};
use uuid::Uuid;

use crate::models::user::{CurrentUser, User};

/// A refresh token's session, and whether the token is still current.
#[derive(FromRow)]
pub struct TokenSession {
    pub session_id: Uuid,
    #[sqlx(flatten)]
    pub user: User,
    pub revoked: bool,
    pub remaining_seconds: f64,
    /// How long ago the token was replaced, or None while it is current.
    pub replaced_seconds_ago: Option<f64>,
}

/// Opens a session that ends after `ttl_seconds` and returns its ID.
pub async fn create(db: impl PgExecutor<'_>, user_id: Uuid, ttl_seconds: f64) -> Result<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO auth_sessions (user_id, expires_at)
         VALUES ($1, now() + make_interval(secs => $2))
         RETURNING id",
    )
    .bind(user_id)
    .bind(ttl_seconds)
    .fetch_one(db)
    .await
}

/// Adds a refresh token to the session.
pub async fn add_token(db: impl PgExecutor<'_>, session_id: Uuid, token_hash: &[u8]) -> Result<()> {
    sqlx::query("INSERT INTO refresh_tokens (token_hash, session_id) VALUES ($1, $2)")
        .bind(token_hash)
        .bind(session_id)
        .execute(db)
        .await?;
    Ok(())
}

/// Returns the user as stored now, if the session is theirs and still active.
pub async fn find_caller(
    db: impl PgExecutor<'_>,
    session_id: Uuid,
    user_id: Uuid,
) -> Result<Option<CurrentUser>> {
    sqlx::query_as(
        "SELECT u.id, u.full_name, u.email, u.role
         FROM auth_sessions s
         JOIN users u ON u.id = s.user_id
         WHERE s.id = $1 AND s.user_id = $2 AND s.revoked_at IS NULL AND s.expires_at > now()",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(db)
    .await
}

/// Locks the session of a refresh token until the transaction ends.
pub async fn lock_by_token(db: impl PgExecutor<'_>, token_hash: &[u8]) -> Result<()> {
    sqlx::query(
        "SELECT 1 FROM auth_sessions
         WHERE id = (SELECT session_id FROM refresh_tokens WHERE token_hash = $1)
         FOR UPDATE",
    )
    .bind(token_hash)
    .execute(db)
    .await?;
    Ok(())
}

/// Returns the session of a refresh token and the state of that token.
pub async fn find_by_token(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> Result<Option<TokenSession>> {
    sqlx::query_as(
        "SELECT s.id AS session_id, u.id, u.full_name, u.email, u.role,
                s.revoked_at IS NOT NULL AS revoked,
                extract(epoch FROM s.expires_at - clock_timestamp())::float8
                    AS remaining_seconds,
                extract(epoch FROM clock_timestamp() - r.replaced_at)::float8
                    AS replaced_seconds_ago
         FROM refresh_tokens r
         JOIN auth_sessions s ON s.id = r.session_id
         JOIN users u ON u.id = s.user_id
         WHERE r.token_hash = $1",
    )
    .bind(token_hash)
    .fetch_optional(db)
    .await
}

/// Marks the session's current token as replaced. Tokens replaced earlier keep their time.
pub async fn replace_current(db: impl PgExecutor<'_>, session_id: Uuid) -> Result<()> {
    sqlx::query(
        "UPDATE refresh_tokens SET replaced_at = clock_timestamp()
         WHERE session_id = $1 AND replaced_at IS NULL",
    )
    .bind(session_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Ends the session that a refresh token belongs to, if there is one.
pub async fn revoke_by_token(db: impl PgExecutor<'_>, token_hash: &[u8]) -> Result<()> {
    sqlx::query(
        "UPDATE auth_sessions s SET revoked_at = now()
         FROM refresh_tokens r
         WHERE r.token_hash = $1 AND s.id = r.session_id AND s.revoked_at IS NULL",
    )
    .bind(token_hash)
    .execute(db)
    .await?;
    Ok(())
}

/// Deletes up to `limit` sessions that have expired, with their tokens. Returns how many.
pub async fn delete_expired(db: impl PgExecutor<'_>, limit: i64) -> Result<u64> {
    let result = sqlx::query(
        "DELETE FROM auth_sessions WHERE id IN (
             SELECT id FROM auth_sessions WHERE expires_at < now()
             LIMIT $1 FOR UPDATE SKIP LOCKED)",
    )
    .bind(limit)
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}
