//! Task link routes.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{
    error::{AppResult, ErrorBody},
    extractors::{AdminUser, ApiJson, ApiPath},
    models::link::{CreateLinkRequest, TaskLink},
    state::AppState,
    workflows::link_tasks,
};

/// Links two tasks. Admin only.
#[utoipa::path(post, path = "/tasks/{id}/links", tag = "tasks", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Task ID")),
    request_body = CreateLinkRequest, responses(
    (status = 201, body = TaskLink),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn create(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<CreateLinkRequest>,
) -> AppResult<(StatusCode, Json<TaskLink>)> {
    let link = link_tasks::link(&state, id, request).await?;
    Ok((StatusCode::CREATED, Json(link)))
}

/// Removes a link. Admin only.
#[utoipa::path(delete, path = "/tasks/{id}/links/{link_id}", tag = "tasks",
    security(("bearer" = [])),
    params(
        ("id" = Uuid, Path, description = "Task ID"),
        ("link_id" = Uuid, Path, description = "Link ID")
    ), responses(
    (status = 204, description = "Removed"),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn delete(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath((id, link_id)): ApiPath<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    link_tasks::unlink(&state, id, link_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
