//! The caller's own tasks, cached per user.

use uuid::Uuid;

use crate::{
    error::AppResult,
    models::{
        task::{AssignedTask, CacheInfo, MyTasksResponse, TaskOwner, TaskSummary},
        user::CurrentUser,
    },
    repositories::tasks,
    state::AppState,
};

/// Returns the caller's tasks, from the cache when possible.
pub async fn view(state: &AppState, caller: CurrentUser) -> AppResult<MyTasksResponse> {
    let (tasks, hit) = load(state, caller.id).await?;
    Ok(MyTasksResponse {
        summary: TaskSummary {
            total_assigned_tasks: tasks.len(),
        },
        user: TaskOwner {
            email: caller.email,
            role: caller.role,
        },
        tasks,
        cache: CacheInfo { hit },
    })
}

/// Returns the user's tasks and whether they came from the cache. Fills the cache on a miss.
async fn load(state: &AppState, user_id: Uuid) -> AppResult<(Vec<AssignedTask>, bool)> {
    let Some(slot) = state.task_cache.open(user_id).await else {
        return Ok((tasks::assigned_to(&state.db, user_id).await?, false));
    };
    if let Some(tasks) = state.task_cache.read(&slot).await {
        return Ok((tasks, true));
    }
    let tasks = tasks::assigned_to(&state.db, user_id).await?;
    state.task_cache.write(&slot, &tasks).await;
    Ok((tasks, false))
}
