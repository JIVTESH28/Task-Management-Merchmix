//! Task editing.

use uuid::Uuid;

use super::{hierarchy, membership, retry_aborted, run_to_completion};
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::{
        status::StatusKey,
        task::{Task, UpdateTaskRequest},
        user::CurrentUser,
    },
    repositories::{
        history,
        tasks::{self, TaskChanges},
    },
    state::AppState,
};

/// Edits a task. Staff may change only the status of their own tasks.
pub async fn update(
    state: &AppState,
    caller: &CurrentUser,
    id: Uuid,
    request: UpdateTaskRequest,
) -> AppResult<Task> {
    let changes = clean_changes(request)?;
    let scope = caller.task_scope();
    let actor_id = caller.id;
    if let Some(staff_id) = scope {
        check_staff_changes(state, id, staff_id, &changes).await?;
    }
    let owned_state = state.clone();
    run_to_completion(state, async move {
        let state = owned_state;
        let (task, assignee) =
            retry_aborted(|| update_in_transaction(&state, scope, actor_id, id, &changes)).await?;
        state.task_cache.invalidate(assignee).await;
        Ok(task)
    })
    .await
}

/// Applies the changes in one transaction. Returns the task and its assignee's ID.
async fn update_in_transaction(
    state: &AppState,
    scope: Option<Uuid>,
    actor_id: Uuid,
    id: Uuid,
    changes: &TaskChanges,
) -> AppResult<(Task, Option<Uuid>)> {
    let mut transaction = state.db.begin().await?;
    if let Some(Some(parent_id)) = changes.parent_id {
        hierarchy::check_new_parent(&mut transaction, id, parent_id).await?;
    }
    let before = history::snapshot(&mut *transaction, &[id]).await?;
    if !tasks::update(&mut *transaction, scope, id, changes).await? {
        return Err(AppError::TASK_NOT_FOUND);
    }
    history::record_changes(&mut *transaction, actor_id, &before).await?;
    let task = tasks::find(&mut *transaction, scope, id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    let assignee_id = tasks::place(&mut *transaction, scope, id)
        .await?
        .and_then(|place| place.assigned_to_id);
    if changes.status.is_some() {
        membership::check_open_task(&mut transaction, &task, assignee_id).await?;
    }
    transaction.commit().await?;
    Ok((task, assignee_id))
}

/// Validates the requested changes and requires at least one.
fn clean_changes(request: UpdateTaskRequest) -> AppResult<TaskChanges> {
    validation::date(request.start_date.flatten())?;
    validation::date(request.due_date.flatten())?;
    let changes = TaskChanges {
        title: request
            .title
            .as_deref()
            .map(validation::title)
            .transpose()?,
        description: request
            .description
            .as_deref()
            .map(validation::description)
            .transpose()?,
        status: request.status,
        priority: request.priority,
        start_date: request.start_date,
        due_date: request.due_date,
        parent_id: request.parent_id,
    };
    if changes == status_only(None) {
        return Err(AppError::Validation("Provide a field to change.".into()));
    }
    Ok(changes)
}

/// Returns changes that touch nothing but the status.
fn status_only(status: Option<StatusKey>) -> TaskChanges {
    TaskChanges {
        title: None,
        description: None,
        status,
        priority: None,
        start_date: None,
        due_date: None,
        parent_id: None,
    }
}

/// Refuses staff changes beyond status. Tasks that are not theirs look missing.
async fn check_staff_changes(
    state: &AppState,
    id: Uuid,
    staff_id: Uuid,
    changes: &TaskChanges,
) -> AppResult<()> {
    if *changes == status_only(changes.status.clone()) {
        return Ok(());
    }
    match tasks::place(&state.db, Some(staff_id), id).await? {
        Some(_) => Err(AppError::Forbidden("Staff can change only the status.")),
        None => Err(AppError::TASK_NOT_FOUND),
    }
}
