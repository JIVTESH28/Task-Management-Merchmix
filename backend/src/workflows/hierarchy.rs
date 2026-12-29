//! Rules for subtasks: one level deep, on the parent's board.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    repositories::{
        boards,
        tasks::{self, TaskPlace},
    },
};

const PARENT_NOT_FOUND: AppError = AppError::NotFound("Parent task not found.");

/// Checks that a new or existing subtask may go under the parent, and returns the board.
///
/// Holds the board's hierarchy until the transaction ends, so the answer stays true.
/// `board_id` is the subtask's board, or None to use the parent's.
pub async fn lock_parent(
    connection: &mut PgConnection,
    parent_id: Uuid,
    board_id: Option<Uuid>,
) -> AppResult<Uuid> {
    let parent = find_parent(connection, parent_id).await?;
    if board_id.is_some_and(|id| id != parent.board_id) {
        return Err(AppError::Validation(
            "A subtask must be on the same board as its parent.".into(),
        ));
    }
    boards::lock_hierarchy(&mut *connection, parent.board_id).await?;
    // The parent may have changed while waiting for the lock.
    let parent = find_parent(connection, parent_id).await?;
    if parent.parent_id.is_some() {
        return Err(AppError::Validation(
            "A subtask cannot have its own subtasks.".into(),
        ));
    }
    Ok(parent.board_id)
}

/// Returns where the parent sits, or 404.
async fn find_parent(connection: &mut PgConnection, id: Uuid) -> AppResult<TaskPlace> {
    tasks::place(&mut *connection, None, id)
        .await?
        .ok_or(PARENT_NOT_FOUND)
}

/// Checks that an existing task may become a subtask of the parent.
pub async fn check_new_parent(
    connection: &mut PgConnection,
    task_id: Uuid,
    parent_id: Uuid,
) -> AppResult<()> {
    if task_id == parent_id {
        return Err(AppError::Validation(
            "A task cannot be its own parent.".into(),
        ));
    }
    let task = tasks::place(&mut *connection, None, task_id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    lock_parent(connection, parent_id, Some(task.board_id)).await?;
    if tasks::has_subtasks(&mut *connection, task_id).await? {
        return Err(AppError::Validation(
            "A task with subtasks cannot become a subtask.".into(),
        ));
    }
    Ok(())
}
