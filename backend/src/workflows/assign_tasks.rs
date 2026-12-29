//! Task assignment.

use std::collections::HashSet;

use uuid::Uuid;

use super::{membership, retry_aborted, run_to_completion};
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::{
        task::{AssignTasksRequest, AssignTasksResponse, Task},
        user::CurrentUser,
    },
    repositories::{history, notifications, tasks, time_entries, users},
    state::AppState,
};

/// Assigns all the tasks to one user, or none of them if any ID is unknown.
pub async fn assign(
    state: &AppState,
    caller: &CurrentUser,
    request: AssignTasksRequest,
) -> AppResult<AssignTasksResponse> {
    let email = validation::email(&request.assignee_email)?;
    let task_ids = unique_task_ids(request.task_ids)?;
    let owned_state = state.clone();
    let actor_id = caller.id;
    run_to_completion(state, async move {
        let state = owned_state;
        let (tasks, affected_users) =
            retry_aborted(|| assign_in_transaction(&state, actor_id, &email, &task_ids)).await?;
        state.task_cache.invalidate(affected_users).await;
        Ok(AssignTasksResponse {
            assigned_count: tasks.len(),
            tasks,
        })
    })
    .await
}

/// Removes repeated IDs and checks the count.
fn unique_task_ids(task_ids: Vec<Uuid>) -> AppResult<Vec<Uuid>> {
    let unique: Vec<Uuid> = task_ids
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if (1..=validation::MAX_TASKS_PER_ASSIGNMENT).contains(&unique.len()) {
        return Ok(unique);
    }
    Err(AppError::Validation(format!(
        "Select between 1 and {} tasks.",
        validation::MAX_TASKS_PER_ASSIGNMENT
    )))
}

/// Moves the tasks and notifies the assignee about the new ones in one transaction.
///
/// Returns the tasks and every user whose list changed.
async fn assign_in_transaction(
    state: &AppState,
    actor_id: Uuid,
    email: &str,
    task_ids: &[Uuid],
) -> AppResult<(Vec<Task>, HashSet<Uuid>)> {
    let mut transaction = state.db.begin().await?;
    let assignee = users::find_by_email(&mut *transaction, email)
        .await?
        .ok_or(AppError::NotFound("Assignee not found."))?;
    let previous = tasks::lock(&mut *transaction, task_ids).await?;
    if previous.len() != task_ids.len() {
        return Err(AppError::NotFound("One or more tasks were not found."));
    }

    membership::require_member(&mut transaction, assignee.id, task_ids).await?;

    let newly_assigned: Vec<Uuid> = previous
        .iter()
        .filter(|task| task.assigned_to_id != Some(assignee.id))
        .map(|task| task.id)
        .collect();
    let before = history::snapshot(&mut *transaction, task_ids).await?;
    tasks::assign(&mut *transaction, task_ids, assignee.id).await?;
    history::record_changes(&mut *transaction, actor_id, &before).await?;
    time_entries::stop_lost(&mut *transaction, &before).await?;
    notifications::create_for_tasks(&mut *transaction, assignee.id, &newly_assigned).await?;
    let assigned = tasks::find_many(&mut *transaction, task_ids).await?;
    transaction.commit().await?;

    let affected_users = previous
        .into_iter()
        .filter_map(|task| task.assigned_to_id)
        .chain([assignee.id])
        .collect();
    Ok((assigned, affected_users))
}
