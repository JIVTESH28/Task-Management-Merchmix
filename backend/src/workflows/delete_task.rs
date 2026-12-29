//! Task deletion.

use uuid::Uuid;

use super::{retry_aborted, run_to_completion};
use crate::{
    error::{AppError, AppResult},
    repositories::{boards, tasks},
    state::AppState,
};

/// Deletes a task and its subtasks.
pub async fn delete(state: &AppState, id: Uuid) -> AppResult<()> {
    let owned_state = state.clone();
    run_to_completion(state, async move {
        let state = owned_state;
        let assignees = retry_aborted(|| delete_in_transaction(&state, id)).await?;
        state.task_cache.invalidate(assignees).await;
        Ok(())
    })
    .await
}

/// Deletes the family in one transaction and returns the IDs of its assignees.
async fn delete_in_transaction(state: &AppState, id: Uuid) -> AppResult<Vec<Uuid>> {
    let mut transaction = state.db.begin().await?;
    let place = tasks::place(&mut *transaction, None, id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    boards::lock_hierarchy(&mut *transaction, place.board_id).await?;
    let family = tasks::lock_family(&mut *transaction, id).await?;
    if family.is_empty() {
        return Err(AppError::TASK_NOT_FOUND);
    }
    tasks::delete(&mut *transaction, id).await?;
    transaction.commit().await?;
    Ok(family
        .into_iter()
        .filter_map(|task| task.assigned_to_id)
        .collect())
}
