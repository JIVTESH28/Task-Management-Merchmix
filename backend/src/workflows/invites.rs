//! Invites: an admin creates a one-time token, and its holder sets a password to join.

use uuid::Uuid;

use super::retry_aborted;
use crate::{
    error::{AppError, AppResult},
    helpers::{secret_token, validation},
    models::{
        invites::{
            AcceptInviteRequest, CreateInviteRequest, CreatedInvite, InvitePreview,
            InvitesResponse, PreviewInviteRequest,
        },
        user::{CurrentUser, User},
    },
    repositories::{
        invites::{self, NewInvite},
        teams, users,
    },
    state::AppState,
};

const TTL_SECONDS: f64 = 7.0 * 24.0 * 60.0 * 60.0;
const MAX_NAME_CHARS: usize = 200;
const MAX_TEAMS: usize = 100;
const EMAIL_TAKEN: AppError = AppError::Conflict("A user with this email already exists.");
/// Wrong, used and expired tokens share this error, so a caller cannot tell them apart.
const INVITE_NOT_VALID: AppError = AppError::NotFound("This invite is not valid or has expired.");

/// Creates an invite and returns its token, which is not stored and cannot be read again.
pub async fn create(
    state: &AppState,
    caller: &CurrentUser,
    request: CreateInviteRequest,
) -> AppResult<CreatedInvite> {
    let token = secret_token::generate();
    let invite = NewInvite {
        email: validation::email(&request.email)?,
        full_name: validation::required_text("Full name", &request.full_name, MAX_NAME_CHARS)?,
        role: request.role,
        team_ids: validation::unique_ids("teams", request.team_ids, 0..=MAX_TEAMS)?,
        token_hash: secret_token::hash(&token),
        created_by_id: caller.id,
        ttl_seconds: TTL_SECONDS,
    };
    let stored = retry_aborted(|| store(state, &invite)).await?;
    Ok(CreatedInvite {
        id: stored.id,
        email: invite.email,
        token,
        expires_at: stored.expires_at,
    })
}

/// Checks the email and teams, then replaces an expired invite for the email with this one.
async fn store(state: &AppState, invite: &NewInvite) -> AppResult<invites::StoredInvite> {
    let mut transaction = state.db.begin().await?;
    if users::find_by_email(&mut *transaction, &invite.email)
        .await?
        .is_some()
    {
        return Err(EMAIL_TAKEN);
    }
    let known_teams = teams::count_existing(&mut *transaction, &invite.team_ids).await?;
    if known_teams != invite.team_ids.len() as i64 {
        return Err(AppError::NotFound("One or more teams were not found."));
    }
    invites::delete_expired(&mut *transaction, &invite.email).await?;
    let stored = invites::create(&mut *transaction, invite)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(source) if source.is_unique_violation() => {
                AppError::Conflict("This email already has a pending invite.")
            }
            // The creator is the only foreign key, so this token belongs to a deleted user.
            Some(source) if source.is_foreign_key_violation() => AppError::Unauthorized,
            _ => error.into(),
        })?;
    transaction.commit().await?;
    Ok(stored)
}

/// Returns the invites that can still be accepted.
pub async fn list(state: &AppState) -> AppResult<InvitesResponse> {
    let invites = invites::list_pending(&state.db).await?;
    Ok(InvitesResponse { invites })
}

/// Withdraws an invite that has not been accepted.
pub async fn delete(state: &AppState, id: Uuid) -> AppResult<()> {
    if invites::delete(&state.db, id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("Invite not found."))
    }
}

/// Returns who a usable token is for.
pub async fn preview(state: &AppState, request: PreviewInviteRequest) -> AppResult<InvitePreview> {
    invites::find_usable(&state.db, &secret_token::hash(&request.token))
        .await?
        .ok_or(INVITE_NOT_VALID)
}

/// Creates the invited user with the chosen password and uses up the token.
pub async fn accept(state: &AppState, request: AcceptInviteRequest) -> AppResult<User> {
    validation::new_password(&request.password)?;
    let token_hash = secret_token::hash(&request.token);
    // Hashing is expensive, so callers without a usable token are turned away before it.
    let invite = invites::find_usable(&state.db, &token_hash)
        .await?
        .ok_or(INVITE_NOT_VALID)?;
    if users::find_by_email(&state.db, &invite.email)
        .await?
        .is_some()
    {
        return Err(EMAIL_TAKEN);
    }
    let hashed_password = state.passwords.hash(request.password).await?;
    retry_aborted(|| redeem(state, &token_hash, &hashed_password)).await
}

/// Claims the invite, creates the user and joins the teams, all or nothing.
async fn redeem(state: &AppState, token_hash: &[u8], hashed_password: &str) -> AppResult<User> {
    let mut transaction = state.db.begin().await?;
    let invite = invites::claim(&mut *transaction, token_hash)
        .await?
        .ok_or(INVITE_NOT_VALID)?;
    let user = invites::create_user(&mut *transaction, &invite, hashed_password)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(source) if source.is_unique_violation() => EMAIL_TAKEN,
            _ => error.into(),
        })?;
    teams::join_existing(&mut *transaction, &invite.team_ids, user.id).await?;
    transaction.commit().await?;
    Ok(user)
}
