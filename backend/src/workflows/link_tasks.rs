//! Links between tasks.

use uuid::Uuid;

use super::retry_aborted;
use crate::{
    error::{AppError, AppResult},
    models::link::{CreateLinkRequest, TaskLink},
    repositories::{links, tasks},
    state::AppState,
};

/// Links two tasks and returns the link as seen from the first one.
pub async fn link(
    state: &AppState,
    task_id: Uuid,
    request: CreateLinkRequest,
) -> AppResult<TaskLink> {
    if request.target_id == task_id {
        return Err(AppError::Validation(
            "A task cannot be linked to itself.".into(),
        ));
    }
    retry_aborted(|| link_in_transaction(state, task_id, &request)).await
}

/// Stores the link in one transaction.
async fn link_in_transaction(
    state: &AppState,
    task_id: Uuid,
    request: &CreateLinkRequest,
) -> AppResult<TaskLink> {
    let mut transaction = state.db.begin().await?;
    // Locking both tasks makes the duplicate check hold for parallel requests.
    let found = tasks::lock(&mut *transaction, &[task_id, request.target_id]).await?;
    if found.len() < 2 {
        return Err(AppError::TASK_NOT_FOUND);
    }
    let id = links::create(&mut *transaction, task_id, request.target_id, request.kind)
        .await?
        .ok_or(AppError::Conflict(
            "These tasks are already linked this way.",
        ))?;
    let task = tasks::find_ref(&mut *transaction, None, request.target_id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    transaction.commit().await?;
    Ok(TaskLink {
        id,
        relation: request.kind.into(),
        task,
    })
}

/// Removes a link from either of its tasks.
pub async fn unlink(state: &AppState, task_id: Uuid, link_id: Uuid) -> AppResult<()> {
    if links::delete(&state.db, task_id, link_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("Link not found."))
    }
}
