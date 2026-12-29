//! Task creation.

use super::{hierarchy, retry_aborted};
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::{
        task::{CreateTaskRequest, Task, TaskPriority, TaskStatus},
        user::CurrentUser,
    },
    repositories::{
        boards::GENERAL_BOARD_ID,
        tasks::{self, NewTask},
    },
    state::AppState,
};

/// Creates an unassigned task owned by the caller.
pub async fn create(
    state: &AppState,
    caller: &CurrentUser,
    request: CreateTaskRequest,
) -> AppResult<Task> {
    validation::date(request.start_date)?;
    validation::date(request.due_date)?;
    let title = validation::title(&request.title)?;
    let description = validation::description(request.description.as_deref().unwrap_or_default())?;
    retry_aborted(|| async {
        let mut transaction = state.db.begin().await?;
        let board_id = match request.parent_id {
            Some(parent_id) => {
                hierarchy::lock_parent(&mut transaction, parent_id, request.board_id).await?
            }
            None => request.board_id.unwrap_or(GENERAL_BOARD_ID),
        };
        let task = NewTask {
            title: title.clone(),
            description: description.clone(),
            status: request.status.unwrap_or(TaskStatus::Todo),
            priority: request.priority.unwrap_or(TaskPriority::Medium),
            created_by_id: caller.id,
            board_id,
            parent_id: request.parent_id,
            start_date: request.start_date,
            due_date: request.due_date,
        };
        let id = tasks::create(&mut *transaction, &task).await?;
        let created = tasks::find(&mut *transaction, None, id)
            .await?
            .ok_or(AppError::TASK_NOT_FOUND)?;
        transaction.commit().await?;
        Ok(created)
    })
    .await
}
