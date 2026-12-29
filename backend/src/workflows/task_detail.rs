//! One task with its parent, subtasks and links.

use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::{task::TaskDetailResponse, user::CurrentUser},
    repositories::{links, tasks},
    state::AppState,
};

/// Returns the task and its relatives. Staff get only tasks assigned to them.
pub async fn view(
    state: &AppState,
    caller: &CurrentUser,
    id: Uuid,
) -> AppResult<TaskDetailResponse> {
    let scope = caller.task_scope();
    let mut connection = state.db.acquire().await?;
    let task = tasks::find(&mut *connection, scope, id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    let parent = match task.parent_id {
        Some(parent_id) => tasks::find_ref(&mut *connection, scope, parent_id).await?,
        None => None,
    };
    let subtasks = tasks::subtasks(&mut *connection, scope, id).await?;
    let links = links::of_task(&mut *connection, scope, id).await?;
    Ok(TaskDetailResponse {
        task,
        parent,
        subtasks,
        links: links.into_iter().map(Into::into).collect(),
    })
}
