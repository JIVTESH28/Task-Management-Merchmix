//! Invite queries. Only token hashes reach the database.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgExecutor, Result};
use uuid::Uuid;

use crate::models::{
    invites::{Invite, InvitePreview},
    user::{Role, User},
};

/// Cleaned values for a new invite.
pub struct NewInvite {
    pub email: String,
    pub full_name: String,
    pub role: Role,
    pub team_ids: Vec<Uuid>,
    pub token_hash: [u8; 32],
    pub created_by_id: Uuid,
    pub ttl_seconds: f64,
}

/// The ID and expiry given to a stored invite.
#[derive(FromRow)]
pub struct StoredInvite {
    pub id: Uuid,
    pub expires_at: DateTime<Utc>,
}

/// What a claimed invite grants.
#[derive(FromRow)]
pub struct ClaimedInvite {
    pub email: String,
    pub full_name: String,
    pub role: Role,
    pub team_ids: Vec<Uuid>,
}

/// Deletes the unaccepted invite for this email if it has expired.
pub async fn delete_expired(db: impl PgExecutor<'_>, email: &str) -> Result<()> {
    sqlx::query(
        "DELETE FROM invites WHERE email = $1 AND accepted_at IS NULL AND expires_at <= now()",
    )
    .bind(email)
    .execute(db)
    .await?;
    Ok(())
}

/// Stores an invite. A second unaccepted invite for the same email breaks a unique index.
pub async fn create(db: impl PgExecutor<'_>, invite: &NewInvite) -> Result<StoredInvite> {
    sqlx::query_as(
        "INSERT INTO invites
             (email, full_name, role, team_ids, token_hash, created_by_id, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6, now() + make_interval(secs => $7))
         RETURNING id, expires_at",
    )
    .bind(&invite.email)
    .bind(&invite.full_name)
    .bind(invite.role)
    .bind(&invite.team_ids)
    .bind(invite.token_hash.as_slice())
    .bind(invite.created_by_id)
    .bind(invite.ttl_seconds)
    .fetch_one(db)
    .await
}

/// Returns unaccepted, unexpired invites, newest first.
pub async fn list_pending(db: impl PgExecutor<'_>) -> Result<Vec<Invite>> {
    sqlx::query_as(
        "SELECT id, email, full_name, role, expires_at
         FROM invites
         WHERE accepted_at IS NULL AND expires_at > now()
         ORDER BY created_at DESC, id",
    )
    .fetch_all(db)
    .await
}

/// Deletes an unaccepted invite. Returns false if there is none with this ID.
pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> Result<bool> {
    let result = sqlx::query("DELETE FROM invites WHERE id = $1 AND accepted_at IS NULL")
        .bind(id)
        .execute(db)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// Returns who a usable token is for. Unknown, used and expired tokens give None.
pub async fn find_usable(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> Result<Option<InvitePreview>> {
    sqlx::query_as(
        "SELECT email, full_name
         FROM invites
         WHERE token_hash = $1 AND accepted_at IS NULL AND expires_at > now()",
    )
    .bind(token_hash)
    .fetch_optional(db)
    .await
}

/// Marks a usable invite as accepted. Unknown, used and expired tokens give None.
pub async fn claim(db: impl PgExecutor<'_>, token_hash: &[u8]) -> Result<Option<ClaimedInvite>> {
    // The UPDATE re-checks its conditions after waiting for the row lock,
    // so only one of several parallel claims succeeds.
    sqlx::query_as(
        "UPDATE invites
         SET accepted_at = now()
         WHERE token_hash = $1 AND accepted_at IS NULL AND expires_at > now()
         RETURNING email, full_name, role, team_ids",
    )
    .bind(token_hash)
    .fetch_optional(db)
    .await
}

/// Creates the invited user. A taken email breaks a unique constraint.
pub async fn create_user(
    db: impl PgExecutor<'_>,
    invite: &ClaimedInvite,
    hashed_password: &str,
) -> Result<User> {
    sqlx::query_as(
        "INSERT INTO users (full_name, email, hashed_password, role)
         VALUES ($1, $2, $3, $4)
         RETURNING id, full_name, email, role",
    )
    .bind(&invite.full_name)
    .bind(&invite.email)
    .bind(hashed_password)
    .bind(invite.role)
    .fetch_one(db)
    .await
}
