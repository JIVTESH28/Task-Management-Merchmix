//! Moving a task to a place in a board column.

use anyhow::anyhow;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{membership, retry_aborted, run_to_completion};
use crate::{
    error::{AppError, AppResult},
    models::{
        task::{MoveTaskRequest, Task},
        user::CurrentUser,
    },
    repositories::{
        columns::{Column, STEP},
        history, tasks,
    },
    state::AppState,
};

/// Smallest gap that still gets split. It stays far above the precision of large positions.
const MIN_GAP: f64 = 1e-3;

/// The place in a column that the caller asked for.
#[derive(Clone, Copy)]
enum Target {
    Below(Uuid),
    Above(Uuid),
    End,
}

impl From<&MoveTaskRequest> for Target {
    /// Uses the task above when given, then the task below, then the end of the column.
    fn from(request: &MoveTaskRequest) -> Self {
        match (request.after_id, request.before_id) {
            (Some(id), _) => Self::Below(id),
            (None, Some(id)) => Self::Above(id),
            (None, None) => Self::End,
        }
    }
}

/// Moves a task and returns it. Staff may move only their own tasks, next to their own tasks.
pub async fn move_task(
    state: &AppState,
    caller: &CurrentUser,
    id: Uuid,
    request: MoveTaskRequest,
) -> AppResult<Task> {
    let scope = caller.task_scope();
    let actor_id = caller.id;
    let owned_state = state.clone();
    run_to_completion(state, async move {
        let state = owned_state;
        let (task, assignee) =
            retry_aborted(|| move_in_transaction(&state, scope, actor_id, id, &request)).await?;
        state.task_cache.invalidate(assignee).await;
        Ok(task)
    })
    .await
}

/// Moves the task in one transaction. Returns it with its assignee's ID.
async fn move_in_transaction(
    state: &AppState,
    scope: Option<Uuid>,
    actor_id: Uuid,
    id: Uuid,
    request: &MoveTaskRequest,
) -> AppResult<(Task, Option<Uuid>)> {
    let mut transaction = state.db.begin().await?;
    let place = tasks::place(&mut *transaction, scope, id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    let column = Column {
        board_id: place.board_id,
        status: request.status.clone(),
        moving_id: id,
    };
    column.lock(&mut *transaction).await?;
    check_neighbours(&mut transaction, &column, request, scope).await?;
    let position = free_position(&mut transaction, &column, request.into()).await?;
    let before = history::snapshot(&mut *transaction, &[id]).await?;
    if !tasks::put(&mut *transaction, scope, id, &request.status, position).await? {
        return Err(AppError::TASK_NOT_FOUND);
    }
    history::record_changes(&mut *transaction, actor_id, &before).await?;
    let task = tasks::find(&mut *transaction, scope, id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    let assignee_id = tasks::place(&mut *transaction, scope, id)
        .await?
        .and_then(|place| place.assigned_to_id);
    membership::check_open_task(&mut transaction, &task, assignee_id).await?;
    transaction.commit().await?;
    Ok((task, assignee_id))
}

/// Requires every given neighbour to be another task in the column that the caller may see.
async fn check_neighbours(
    connection: &mut PgConnection,
    column: &Column,
    request: &MoveTaskRequest,
    scope: Option<Uuid>,
) -> AppResult<()> {
    for id in [request.after_id, request.before_id].into_iter().flatten() {
        let position = column.position_of(&mut *connection, id, scope).await?;
        if position.is_none() {
            return Err(AppError::Validation(
                "before_id and after_id must be other tasks in the target column.".into(),
            ));
        }
    }
    Ok(())
}

/// Returns a free position at the target, spreading the column first if it is too tight.
async fn free_position(
    connection: &mut PgConnection,
    column: &Column,
    target: Target,
) -> AppResult<f64> {
    if let Some(position) = split_gap(connection, column, target).await? {
        return Ok(position);
    }
    column.spread(&mut *connection).await?;
    split_gap(connection, column, target)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow!("no gap after spreading the column")))
}

/// Returns the middle of the gap at the target, or None when the gap is too small.
async fn split_gap(
    connection: &mut PgConnection,
    column: &Column,
    target: Target,
) -> AppResult<Option<f64>> {
    let (above, below) = match target {
        Target::End => (column.last(&mut *connection).await?, None),
        Target::Below(id) => {
            let above = anchor(connection, column, id).await?;
            let below = column.below(&mut *connection, (above, id)).await?;
            (Some(above), below)
        }
        Target::Above(id) => {
            let below = anchor(connection, column, id).await?;
            let above = column.above(&mut *connection, (below, id)).await?;
            (above, Some(below))
        }
    };
    Ok(middle(above, below))
}

/// Returns the current position of the task the move is relative to.
async fn anchor(connection: &mut PgConnection, column: &Column, id: Uuid) -> AppResult<f64> {
    column
        .position_of(&mut *connection, id, None)
        .await?
        .ok_or_else(|| AppError::Validation("The neighbouring task has just moved.".into()))
}

/// Returns a position between two neighbours, or None when they are too close.
fn middle(above: Option<f64>, below: Option<f64>) -> Option<f64> {
    match (above, below) {
        (Some(above), Some(below)) if below - above < MIN_GAP => None,
        (Some(above), Some(below)) => Some(above + (below - above) / 2.0),
        (Some(above), None) => Some(above + STEP),
        (None, Some(below)) => Some(below - STEP),
        (None, None) => Some(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_stays_between_neighbours() {
        assert_eq!(middle(Some(1.0), Some(2.0)), Some(1.5));
        assert_eq!(middle(Some(1.0), None), Some(1.0 + STEP));
        assert_eq!(middle(None, Some(1.0)), Some(1.0 - STEP));
        assert_eq!(middle(None, None), Some(0.0));
        assert_eq!(middle(Some(1.0), Some(1.0)), None);
    }
}
