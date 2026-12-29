//! Notification routes.

use axum::{Json, extract::State, http::StatusCode};

use crate::{
    error::{AppResult, ErrorBody},
    models::{notification::NotificationsResponse, user::CurrentUser},
    state::AppState,
    workflows::notifications,
};

/// Returns the caller's 20 newest notifications and the unread count.
#[utoipa::path(get, path = "/notifications", tag = "notifications", security(("bearer" = [])),
    responses(
    (status = 200, body = NotificationsResponse),
    (status = 401, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    caller: CurrentUser,
) -> AppResult<Json<NotificationsResponse>> {
    notifications::list(&state, &caller).await.map(Json)
}

/// Marks all of the caller's notifications as read.
#[utoipa::path(post, path = "/notifications/read", tag = "notifications",
    security(("bearer" = [])), responses(
    (status = 204, description = "Marked as read"),
    (status = 401, body = ErrorBody)
))]
pub async fn mark_read(
    State(state): State<AppState>,
    caller: CurrentUser,
) -> AppResult<StatusCode> {
    notifications::mark_all_read(&state, &caller).await?;
    Ok(StatusCode::NO_CONTENT)
}
