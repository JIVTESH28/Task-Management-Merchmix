//! Routes registered only in development.

use axum::{Json, extract::State};

use crate::{
    error::{AppResult, ErrorBody},
    extractors::ApiQuery,
    models::{
        auth::{EmailLogQuery, EmailLogResponse},
        user::UsersResponse,
    },
    state::AppState,
    workflows::{email_log, seed},
};

/// Creates or refreshes Admin and James Bond. Safe to repeat.
#[utoipa::path(post, path = "/seed/users", tag = "development", responses(
    (status = 200, body = UsersResponse)
))]
pub async fn seed_users(State(state): State<AppState>) -> AppResult<Json<UsersResponse>> {
    seed::seed_users(&state).await.map(Json)
}

/// Returns the newest login email with its readable code.
#[utoipa::path(get, path = "/dev/email-logs/latest", tag = "development",
    params(EmailLogQuery), responses(
    (status = 200, body = EmailLogResponse),
    (status = 400, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn latest_email_log(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<EmailLogQuery>,
) -> AppResult<Json<EmailLogResponse>> {
    email_log::latest(&state, query).await.map(Json)
}
