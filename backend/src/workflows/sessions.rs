//! Sign-in sessions: opening, checking, refreshing and ending them.

use std::time::Duration;

use sqlx::PgConnection;
use uuid::Uuid;

use super::retry_aborted;
use crate::{
    error::{AppError, AppResult},
    helpers::secret_token,
    models::{
        auth::{SignedIn, TokenResponse},
        user::{CurrentUser, User},
    },
    repositories::sessions,
    state::AppState,
};

/// How long a replaced refresh token still counts as a repeat of the same request.
const REPEAT_WINDOW_SECONDS: f64 = 10.0;

/// Opens a session for the user and returns its first tokens.
pub async fn open(
    state: &AppState,
    connection: &mut PgConnection,
    user: User,
) -> AppResult<SignedIn> {
    let ttl = state.config.refresh_ttl;
    let session_id = sessions::create(&mut *connection, user.id, ttl.as_secs_f64()).await?;
    issue_tokens(state, connection, user, session_id, ttl).await
}

/// Adds a refresh token to the session and signs an access token for it.
///
/// `remaining` is the session's time left. No token outlives it.
async fn issue_tokens(
    state: &AppState,
    connection: &mut PgConnection,
    user: User,
    session_id: Uuid,
    remaining: Duration,
) -> AppResult<SignedIn> {
    let refresh_token = secret_token::generate();
    let token_hash = secret_token::hash(&refresh_token);
    sessions::add_token(&mut *connection, session_id, &token_hash).await?;
    let access_ttl = state.config.jwt_ttl.min(remaining);
    Ok(SignedIn {
        body: TokenResponse {
            access_token: state.tokens.issue(user.id, session_id, access_ttl)?,
            token_type: "Bearer",
            expires_in_seconds: access_ttl.as_secs(),
            user,
        },
        refresh_token,
        refresh_expires_in_seconds: remaining.as_secs(),
    })
}

/// Returns the user behind an access token, with the role stored now.
pub async fn authenticate(state: &AppState, access_token: &str) -> AppResult<CurrentUser> {
    let claims = state.tokens.verify(access_token)?;
    sessions::find_caller(&state.db, claims.sid, claims.sub)
        .await?
        .ok_or(AppError::Unauthorized)
}

/// Replaces the session's current refresh token and returns new tokens.
///
/// A token replaced longer ago than the repeat window may be stolen, so it ends the session.
pub async fn refresh(state: &AppState, refresh_token: &str) -> AppResult<SignedIn> {
    let token_hash = secret_token::hash(refresh_token);
    retry_aborted(|| rotate(state, &token_hash))
        .await?
        .ok_or(AppError::Unauthorized)
}

/// Rotates the token in one transaction. Returns None after ending a session on reuse.
async fn rotate(state: &AppState, token_hash: &[u8]) -> AppResult<Option<SignedIn>> {
    let mut transaction = state.db.begin().await?;
    sessions::lock_by_token(&mut *transaction, token_hash).await?;
    let session = sessions::find_by_token(&mut *transaction, token_hash)
        .await?
        .filter(|session| !session.revoked && session.remaining_seconds >= 1.0)
        .ok_or(AppError::Unauthorized)?;
    let reused = session
        .replaced_seconds_ago
        .is_some_and(|seconds| seconds > REPEAT_WINDOW_SECONDS);
    let signed_in = if reused {
        tracing::warn!(session_id = %session.session_id, "old refresh token reused, session ended");
        sessions::revoke_by_token(&mut *transaction, token_hash).await?;
        None
    } else {
        sessions::replace_current(&mut *transaction, session.session_id).await?;
        let remaining = Duration::from_secs_f64(session.remaining_seconds);
        let (user, id) = (session.user, session.session_id);
        Some(issue_tokens(state, &mut transaction, user, id, remaining).await?)
    };
    transaction.commit().await?;
    Ok(signed_in)
}

/// Ends the session of a refresh token. An unknown token changes nothing.
pub async fn end(state: &AppState, refresh_token: &str) -> AppResult<()> {
    let token_hash = secret_token::hash(refresh_token);
    Ok(sessions::revoke_by_token(&state.db, &token_hash).await?)
}
