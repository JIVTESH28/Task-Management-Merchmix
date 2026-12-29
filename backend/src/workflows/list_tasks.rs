//! The admin task list.

use crate::{
    error::{AppError, AppResult},
    models::task::{TaskPageQuery, TaskPageResponse},
    repositories::tasks,
    state::AppState,
};

const DEFAULT_PAGE_SIZE: i64 = 50;
const MAX_PAGE_SIZE: i64 = 100;

/// Returns one page of all tasks and the total count.
pub async fn page(state: &AppState, query: TaskPageQuery) -> AppResult<TaskPageResponse> {
    let limit = query.limit.unwrap_or(DEFAULT_PAGE_SIZE);
    let offset = query.offset.unwrap_or(0);
    if !(1..=MAX_PAGE_SIZE).contains(&limit) {
        return Err(AppError::Validation(format!(
            "limit must be between 1 and {MAX_PAGE_SIZE}."
        )));
    }
    if offset < 0 {
        return Err(AppError::Validation("offset must not be negative.".into()));
    }
    let mut connection = state.db.acquire().await?;
    Ok(TaskPageResponse {
        tasks: tasks::page(&mut *connection, limit, offset).await?,
        total: tasks::count(&mut *connection).await?,
    })
}
