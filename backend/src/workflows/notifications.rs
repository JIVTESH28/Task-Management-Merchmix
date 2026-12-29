//! In-app notifications.

use crate::{
    error::AppResult,
    models::{notification::NotificationsResponse, user::CurrentUser},
    repositories::notifications,
    state::AppState,
};

const PAGE_SIZE: i64 = 20;

/// Returns the caller's newest notifications and unread count.
pub async fn list(state: &AppState, caller: &CurrentUser) -> AppResult<NotificationsResponse> {
    let mut connection = state.db.acquire().await?;
    Ok(NotificationsResponse {
        notifications: notifications::newest(&mut *connection, caller.id, PAGE_SIZE).await?,
        unread_count: notifications::count_unread(&mut *connection, caller.id).await?,
    })
}

/// Marks all of the caller's notifications as read.
pub async fn mark_all_read(state: &AppState, caller: &CurrentUser) -> AppResult<()> {
    Ok(notifications::mark_all_read(&state.db, caller.id).await?)
}
