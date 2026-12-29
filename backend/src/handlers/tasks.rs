//! Task routes.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{
    error::{AppResult, ErrorBody},
    extractors::{AdminUser, ApiJson, ApiPath, ApiQuery},
    models::{
        task::{
            AssignTasksRequest, AssignTasksResponse, CreateTaskRequest, MoveTaskRequest,
            MyTasksResponse, Task, TaskDetailResponse, TaskPageQuery, TaskPageResponse,
            UpdateTaskRequest,
        },
        user::CurrentUser,
    },
    state::AppState,
    workflows::{
        assign_tasks, create_task, delete_task, list_tasks, move_task, my_tasks, task_detail,
        update_task,
    },
};

/// Creates a task. Admin only.
#[utoipa::path(post, path = "/tasks", tag = "tasks", security(("bearer" = [])),
    request_body = CreateTaskRequest, responses(
    (status = 201, body = Task),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody)
))]
pub async fn create(
    State(state): State<AppState>,
    AdminUser(caller): AdminUser,
    ApiJson(request): ApiJson<CreateTaskRequest>,
) -> AppResult<(StatusCode, Json<Task>)> {
    let task = create_task::create(&state, &caller, request).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

/// Lists all tasks, newest first. Admin only.
#[utoipa::path(get, path = "/tasks", tag = "tasks", security(("bearer" = [])),
    params(TaskPageQuery), responses(
    (status = 200, body = TaskPageResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiQuery(query): ApiQuery<TaskPageQuery>,
) -> AppResult<Json<TaskPageResponse>> {
    list_tasks::page(&state, query).await.map(Json)
}

/// Assigns tasks to one user, all or nothing. Admin only.
#[utoipa::path(post, path = "/tasks/assign", tag = "tasks", security(("bearer" = [])),
    request_body = AssignTasksRequest, responses(
    (status = 200, body = AssignTasksResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn assign(
    State(state): State<AppState>,
    AdminUser(caller): AdminUser,
    ApiJson(request): ApiJson<AssignTasksRequest>,
) -> AppResult<Json<AssignTasksResponse>> {
    assign_tasks::assign(&state, &caller, request)
        .await
        .map(Json)
}

/// Edits a task. Admins change any field, staff only the status of their own tasks.
#[utoipa::path(patch, path = "/tasks/{id}", tag = "tasks", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")),
    request_body = UpdateTaskRequest, responses(
    (status = 200, body = Task),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn update(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<UpdateTaskRequest>,
) -> AppResult<Json<Task>> {
    update_task::update(&state, &caller, id, request)
        .await
        .map(Json)
}

/// Returns the caller's assigned tasks. `cache.hit` tells whether they came from Redis.
#[utoipa::path(get, path = "/tasks/view-my-tasks", tag = "tasks", security(("bearer" = [])),
    responses(
    (status = 200, body = MyTasksResponse),
    (status = 401, body = ErrorBody)
))]
pub async fn view_my_tasks(
    State(state): State<AppState>,
    caller: CurrentUser,
) -> AppResult<Json<MyTasksResponse>> {
    my_tasks::view(&state, caller).await.map(Json)
}

/// Returns a task with its parent, subtasks and links. Staff can open only their own tasks.
#[utoipa::path(get, path = "/tasks/{id}", tag = "tasks", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")), responses(
    (status = 200, body = TaskDetailResponse),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn detail(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<Json<TaskDetailResponse>> {
    task_detail::view(&state, &caller, id).await.map(Json)
}

/// Deletes a task and its subtasks. Admin only.
#[utoipa::path(delete, path = "/tasks/{id}", tag = "tasks", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")), responses(
    (status = 204, description = "Deleted"),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn delete(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<StatusCode> {
    delete_task::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Moves a task to a place in a column. Staff can move only their own tasks.
#[utoipa::path(post, path = "/tasks/{id}/move", tag = "tasks", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")),
    request_body = MoveTaskRequest, responses(
    (status = 200, body = Task),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn move_to(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<MoveTaskRequest>,
) -> AppResult<Json<Task>> {
    move_task::move_task(&state, &caller, id, request)
        .await
        .map(Json)
}
