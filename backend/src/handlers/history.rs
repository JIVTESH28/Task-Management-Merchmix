//! Task history handler.

use axum::{Json, extract::State};
use uuid::Uuid;

use crate::{
    error::{AppResult, ErrorBody},
    extractors::ApiPath,
    models::{history::HistoryResponse, user::CurrentUser},
    state::AppState,
    workflows::history,
};

/// Lists a task's changes, newest first. Staff need to be the assignee.
#[utoipa::path(get, path = "/tasks/{id}/history", tag = "tasks", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")), responses(
    (status = 200, body = HistoryResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<Json<HistoryResponse>> {
    history::of_task(&state, &caller, id).await.map(Json)
}
