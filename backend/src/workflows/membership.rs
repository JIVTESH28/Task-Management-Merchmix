//! Rule that open tasks belong to members of the board's team.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::task::{Task, TaskStatus},
    repositories::boards,
};

/// Requires the user to be in the team of every task's board until the transaction ends.
pub async fn require_member(
    connection: &mut PgConnection,
    user_id: Uuid,
    task_ids: &[Uuid],
) -> AppResult<()> {
    if boards::lock_memberships(&mut *connection, user_id, task_ids).await? {
        Ok(())
    } else {
        Err(AppError::Validation(
            "The assignee must be a member of the board's team.".into(),
        ))
    }
}

/// Requires the assignee of a changed task to be a member, unless the task is done.
pub async fn check_open_task(
    connection: &mut PgConnection,
    task: &Task,
    assignee_id: Option<Uuid>,
) -> AppResult<()> {
    match assignee_id {
        Some(user_id) if task.status != TaskStatus::Done => {
            require_member(connection, user_id, &[task.id]).await
        }
        _ => Ok(()),
    }
}
