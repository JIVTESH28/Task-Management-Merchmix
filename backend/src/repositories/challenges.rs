//! Login challenge queries.
//!
//! Callers hold the user's row lock while they change challenges, so one user's logins and
//! code checks happen one after another.

use sqlx::{FromRow, PgExecutor, Result};
use uuid::Uuid;

use crate::models::auth::NewChallenge;

/// Window in which a user's wrong codes are counted.
const WRONG_CODE_WINDOW_SECONDS: f64 = 15.0 * 60.0;

/// A user's recent wrong codes.
#[derive(FromRow)]
pub struct WrongCodes {
    pub count: i64,
    /// Time until the oldest one leaves the window.
    pub oldest_leaves_in_seconds: Option<f64>,
}

/// Cancels the user's unused challenges.
pub async fn cancel_unused(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<()> {
    sqlx::query(
        "UPDATE login_challenges SET cancelled_at = now()
         WHERE user_id = $1 AND consumed_at IS NULL AND cancelled_at IS NULL",
    )
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Stores a challenge and its email log together.
pub async fn create(db: impl PgExecutor<'_>, challenge: &NewChallenge<'_>) -> Result<()> {
    sqlx::query(
        "WITH challenge AS (
             INSERT INTO login_challenges (id, user_id, code_hash, expires_at)
             VALUES ($1, $2, $3, clock_timestamp() + make_interval(secs => $4))
             RETURNING id
         )
         INSERT INTO email_logs (login_challenge_id, to_email, subject)
         SELECT id, $5, $6 FROM challenge",
    )
    .bind(challenge.id)
    .bind(challenge.user_id)
    .bind(challenge.code_hash)
    .bind(challenge.ttl_seconds)
    .bind(challenge.to_email)
    .bind(challenge.subject)
    .execute(db)
    .await?;
    Ok(())
}

/// Returns whose challenge this is, if it exists.
pub async fn owner(db: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Uuid>> {
    sqlx::query_scalar("SELECT user_id FROM login_challenges WHERE id = $1")
        .bind(id)
        .fetch_optional(db)
        .await
}

/// Reports whether the code hash is right, or None when the challenge no longer takes codes.
pub async fn check(
    db: impl PgExecutor<'_>,
    id: Uuid,
    code_hash: &[u8],
    max_attempts: i32,
) -> Result<Option<bool>> {
    sqlx::query_scalar(
        "SELECT code_hash = $2 FROM login_challenges
         WHERE id = $1
           AND consumed_at IS NULL
           AND cancelled_at IS NULL
           AND expires_at > clock_timestamp()
           AND attempts < $3",
    )
    .bind(id)
    .bind(code_hash)
    .bind(max_attempts)
    .fetch_optional(db)
    .await
}

/// Counts an attempt and, after the right code, uses the challenge up.
pub async fn record_attempt(db: impl PgExecutor<'_>, id: Uuid, right_code: bool) -> Result<()> {
    sqlx::query(
        "UPDATE login_challenges
         SET attempts = attempts + 1, consumed_at = CASE WHEN $2 THEN now() END
         WHERE id = $1",
    )
    .bind(id)
    .bind(right_code)
    .execute(db)
    .await?;
    Ok(())
}

/// Remembers a wrong code for the per-user limit.
pub async fn add_wrong_code(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<()> {
    sqlx::query("INSERT INTO wrong_codes (user_id) VALUES ($1)")
        .bind(user_id)
        .execute(db)
        .await?;
    Ok(())
}

/// Returns the user's wrong codes inside the window, across all challenges.
pub async fn recent_wrong_codes(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<WrongCodes> {
    sqlx::query_as(
        "SELECT count(*) AS count,
                extract(epoch FROM min(failed_at) + make_interval(secs => $2)
                    - clock_timestamp())::float8 AS oldest_leaves_in_seconds
         FROM wrong_codes
         WHERE user_id = $1 AND failed_at > clock_timestamp() - make_interval(secs => $2)",
    )
    .bind(user_id)
    .bind(WRONG_CODE_WINDOW_SECONDS)
    .fetch_one(db)
    .await
}

/// Deletes up to `limit` challenges that expired over a day ago, with their email logs.
/// Returns how many.
pub async fn delete_expired(db: impl PgExecutor<'_>, limit: i64) -> Result<u64> {
    let result = sqlx::query(
        "DELETE FROM login_challenges WHERE id IN (
             SELECT id FROM login_challenges WHERE expires_at < now() - interval '1 day'
             LIMIT $1 FOR UPDATE SKIP LOCKED)",
    )
    .bind(limit)
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

/// Deletes up to `limit` wrong codes that are outside the window. Returns how many.
pub async fn delete_old_wrong_codes(db: impl PgExecutor<'_>, limit: i64) -> Result<u64> {
    let result = sqlx::query(
        "DELETE FROM wrong_codes WHERE id IN (
             SELECT id FROM wrong_codes WHERE failed_at < now() - make_interval(secs => $2)
             LIMIT $1 FOR UPDATE SKIP LOCKED)",
    )
    .bind(limit)
    .bind(WRONG_CODE_WINDOW_SECONDS)
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}
