//! Second sign-in step: the emailed code. The right code opens a session.

use std::net::IpAddr;

use uuid::Uuid;

use super::{retry_aborted, sessions};
use crate::{
    error::{AppError, AppResult},
    helpers::{otp, validation},
    models::auth::{SignedIn, VerifyRequest},
    repositories::{challenges, users},
    state::AppState,
};

const MAX_WRONG_CODES_PER_USER: i64 = 10;

/// Exchanges a challenge and its code for a new session.
pub async fn verify(state: &AppState, ip: IpAddr, request: VerifyRequest) -> AppResult<SignedIn> {
    let code = validation::otp_code(&request.code)?;
    let id = request.login_challenge_id;
    let code_hash = otp::hash_code(&state.config.otp_hmac_secret, id, code);
    let signed_in = retry_aborted(|| answer_challenge(state, id, &code_hash))
        .await?
        .ok_or(AppError::InvalidCode)?;
    state
        .login_limiter
        .clear(&signed_in.body.user.email, ip)
        .await;
    Ok(signed_in)
}

/// Spends one attempt on the challenge. Returns the new session, or None for a wrong code.
async fn answer_challenge(
    state: &AppState,
    id: Uuid,
    code_hash: &[u8],
) -> AppResult<Option<SignedIn>> {
    let mut transaction = state.db.begin().await?;
    let user_id = challenges::owner(&mut *transaction, id)
        .await?
        .ok_or(AppError::InvalidCode)?;
    // Everything below runs one at a time per user, so parallel guesses cannot pass a limit.
    let user = users::lock(&mut *transaction, user_id)
        .await?
        .ok_or(AppError::InvalidCode)?;
    let max_attempts = state.config.otp_max_attempts;
    let right_code = challenges::check(&mut *transaction, id, code_hash, max_attempts)
        .await?
        .ok_or(AppError::InvalidCode)?;
    let wrong_codes = challenges::recent_wrong_codes(&mut *transaction, user_id).await?;
    if wrong_codes.count >= MAX_WRONG_CODES_PER_USER {
        let wait = wrong_codes.oldest_leaves_in_seconds.unwrap_or_default();
        return Err(AppError::RateLimited {
            retry_after_seconds: wait.ceil().max(1.0) as u64,
        });
    }

    challenges::record_attempt(&mut *transaction, id, right_code).await?;
    let signed_in = if right_code {
        Some(sessions::open(state, &mut transaction, user).await?)
    } else {
        challenges::add_wrong_code(&mut *transaction, user_id).await?;
        None
    };
    transaction.commit().await?;
    Ok(signed_in)
}
