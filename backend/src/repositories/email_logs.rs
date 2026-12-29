//! Email log queries.

use sqlx::{PgExecutor, Result};

use crate::models::auth::EmailLog;

/// Returns the newest email to any recipient, if any.
pub async fn latest(db: impl PgExecutor<'_>) -> Result<Option<EmailLog>> {
    sqlx::query_as(
        "SELECT login_challenge_id, to_email, subject, created_at
         FROM email_logs
         ORDER BY created_at DESC, id
         LIMIT 1",
    )
    .fetch_optional(db)
    .await
}

/// Returns the newest email to this normalised address, if any.
pub async fn latest_for(db: impl PgExecutor<'_>, email: &str) -> Result<Option<EmailLog>> {
    sqlx::query_as(
        "SELECT login_challenge_id, to_email, subject, created_at
         FROM email_logs
         WHERE to_email = $1
         ORDER BY created_at DESC, id
         LIMIT 1",
    )
    .bind(email)
    .fetch_optional(db)
    .await
}
