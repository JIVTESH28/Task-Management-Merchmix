//! Development view of sent emails.

use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::auth::{EmailLogQuery, EmailLogResponse},
    repositories::email_logs,
    state::AppState,
};

/// Returns the newest email with its readable code, optionally for one recipient.
pub async fn latest(state: &AppState, query: EmailLogQuery) -> AppResult<EmailLogResponse> {
    let log = match query.email {
        Some(email) => email_logs::latest_for(&state.db, &validation::email(&email)?).await?,
        None => email_logs::latest(&state.db).await?,
    }
    .ok_or(AppError::NotFound("No email has been sent yet."))?;
    let code = state
        .mailbox
        .read_code(log.login_challenge_id)
        .await
        .ok_or(AppError::NotFound(
            "The latest code is no longer available.",
        ))?;
    Ok(EmailLogResponse {
        to: log.to_email,
        subject: log.subject,
        code,
        login_challenge_id: log.login_challenge_id,
        created_at: log.created_at,
    })
}
