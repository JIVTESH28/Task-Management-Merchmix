//! What happened to a task.

use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::{history::HistoryResponse, user::CurrentUser},
    repositories::{history, tasks},
    state::AppState,
};

const MAX_EVENTS: i64 = 200;

/// Returns the task's newest changes. Staff see only tasks assigned to them.
pub async fn of_task(
    state: &AppState,
    caller: &CurrentUser,
    task_id: Uuid,
) -> AppResult<HistoryResponse> {
    let mut connection = state.db.acquire().await?;
    tasks::place(&mut *connection, caller.task_scope(), task_id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    let events = history::of_task(&mut *connection, task_id, MAX_EVENTS).await?;
    Ok(HistoryResponse { events })
}
