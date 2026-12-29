//! First sign-in step: the password. It leads to a challenge and never to a token.

use std::net::IpAddr;

use uuid::Uuid;

use super::retry_aborted;
use crate::{
    error::{AppError, AppResult},
    helpers::{otp, validation},
    models::auth::{LoginRequest, LoginResponse, NewChallenge},
    repositories::{challenges, users},
    state::AppState,
};

const EMAIL_SUBJECT: &str = "Your sign-in code";

/// Checks the password, sends a code and returns the challenge it answers.
pub async fn login(
    state: &AppState,
    ip: IpAddr,
    request: LoginRequest,
) -> AppResult<LoginResponse> {
    let email = validation::email(&request.email)?;
    validation::password(&request.password)?;
    state.login_limiter.start_attempt(&email, ip).await?;

    let (user, hash) = users::find_credentials(&state.db, &email)
        .await?
        .map(|found| (found.user, found.hashed_password))
        .unzip();
    let password_matches = state.passwords.verify(request.password, hash).await?;
    let Some(user) = user.filter(|_| password_matches) else {
        state.login_limiter.record_failure(ip).await;
        return Err(AppError::InvalidCredentials);
    };

    Ok(LoginResponse {
        login_challenge_id: start_challenge(state, user.id, &email).await?,
        expires_in_seconds: state.config.otp_ttl.as_secs(),
        message: "We sent a 6-digit code to your email.",
    })
}

/// Creates a challenge, logs its email and sends the code. Returns the challenge ID.
async fn start_challenge(state: &AppState, user_id: Uuid, email: &str) -> AppResult<Uuid> {
    let id = Uuid::new_v4();
    let code = otp::generate_code();
    // The code is held first, so an email log is never visible before its code.
    state.mailbox.hold_code(id, &code).await;
    let challenge = NewChallenge {
        id,
        user_id,
        code_hash: &otp::hash_code(&state.config.otp_hmac_secret, id, &code),
        ttl_seconds: state.config.otp_ttl.as_secs_f64(),
        to_email: email,
        subject: EMAIL_SUBJECT,
    };
    retry_aborted(|| store_challenge(state, &challenge)).await?;
    state.mailbox.announce_code(email, &code);
    Ok(id)
}

/// Replaces the user's unused challenges with the new one in one transaction.
async fn store_challenge(state: &AppState, challenge: &NewChallenge<'_>) -> AppResult<()> {
    let mut transaction = state.db.begin().await?;
    users::lock(&mut *transaction, challenge.user_id)
        .await?
        .ok_or(AppError::InvalidCredentials)?;
    challenges::cancel_unused(&mut *transaction, challenge.user_id).await?;
    challenges::create(&mut *transaction, challenge).await?;
    transaction.commit().await?;
    Ok(())
}
