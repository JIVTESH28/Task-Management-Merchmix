//! Timer and logged time handlers.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{
    error::{AppResult, ErrorBody},
    extractors::{ApiJson, ApiPath},
    models::{
        time_entry::{
            LogTimeRequest, StopTimerRequest, TaskTimeResponse, TimeEntry, TimerResponse,
        },
        user::CurrentUser,
    },
    state::AppState,
    workflows::time_entries,
};

/// Returns the caller's running timer, or null.
#[utoipa::path(get, path = "/timer", tag = "time", security(("bearer" = [])), responses(
    (status = 200, body = TimerResponse),
    (status = 401, body = ErrorBody)
))]
pub async fn current(
    State(state): State<AppState>,
    caller: CurrentUser,
) -> AppResult<Json<TimerResponse>> {
    time_entries::current(&state, &caller).await.map(Json)
}

/// Starts a timer on a task and saves the caller's other one. Staff need to be the assignee.
#[utoipa::path(post, path = "/tasks/{id}/timer", tag = "time", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")), responses(
    (status = 201, body = TimeEntry),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn start(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<(StatusCode, Json<TimeEntry>)> {
    let entry = time_entries::start(&state, &caller, id).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

/// Stops the caller's timer and saves it.
#[utoipa::path(post, path = "/timer/stop", tag = "time", security(("bearer" = [])),
    request_body = StopTimerRequest, responses(
    (status = 200, body = TimeEntry),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn stop(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiJson(request): ApiJson<StopTimerRequest>,
) -> AppResult<Json<TimeEntry>> {
    time_entries::stop(&state, &caller, request).await.map(Json)
}

/// Lists time logged on a task. Staff see only their own.
#[utoipa::path(get, path = "/tasks/{id}/time", tag = "time", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")), responses(
    (status = 200, body = TaskTimeResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<Json<TaskTimeResponse>> {
    time_entries::of_task(&state, &caller, id).await.map(Json)
}

/// Logs time on a task by hand. Staff need to be the assignee.
#[utoipa::path(post, path = "/tasks/{id}/time", tag = "time", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")),
    request_body = LogTimeRequest, responses(
    (status = 201, body = TimeEntry),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn log(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<LogTimeRequest>,
) -> AppResult<(StatusCode, Json<TimeEntry>)> {
    let entry = time_entries::log(&state, &caller, id, request).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

/// Deletes a time entry. Staff can delete only their own.
#[utoipa::path(delete, path = "/time/{id}", tag = "time", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Time entry ID")), responses(
    (status = 204, description = "Deleted"),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn delete(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<StatusCode> {
    time_entries::delete(&state, &caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
