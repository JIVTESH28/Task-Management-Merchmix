//! Task status routes.

use axum::{Json, extract::State, http::StatusCode};

use crate::{
    error::{AppResult, ErrorBody},
    extractors::{AdminUser, ApiJson, ApiPath},
    models::{
        status::{CreateStatusRequest, Status, StatusKey, StatusesResponse, UpdateStatusRequest},
        user::CurrentUser,
    },
    state::AppState,
    workflows::statuses,
};

/// Lists the statuses in board order.
#[utoipa::path(get, path = "/statuses", tag = "statuses", security(("bearer" = [])), responses(
    (status = 200, body = StatusesResponse),
    (status = 401, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    _caller: CurrentUser,
) -> AppResult<Json<StatusesResponse>> {
    statuses::list(&state).await.map(Json)
}

/// Adds a status after the last one of its category. Admin only.
#[utoipa::path(post, path = "/statuses", tag = "statuses", security(("bearer" = [])),
    request_body = CreateStatusRequest, responses(
    (status = 201, body = Status),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn create(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiJson(request): ApiJson<CreateStatusRequest>,
) -> AppResult<(StatusCode, Json<Status>)> {
    let status = statuses::create(&state, request).await?;
    Ok((StatusCode::CREATED, Json(status)))
}

/// Renames or moves a status. Admin only.
#[utoipa::path(patch, path = "/statuses/{key}", tag = "statuses", security(("bearer" = [])),
    params(("key" = String, Path, description = "Status key")),
    request_body = UpdateStatusRequest, responses(
    (status = 200, body = Status),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn update(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath(key): ApiPath<StatusKey>,
    ApiJson(request): ApiJson<UpdateStatusRequest>,
) -> AppResult<Json<Status>> {
    statuses::update(&state, key, request).await.map(Json)
}

/// Deletes an added status that no task uses. Admin only.
#[utoipa::path(delete, path = "/statuses/{key}", tag = "statuses", security(("bearer" = [])),
    params(("key" = String, Path, description = "Status key")), responses(
    (status = 204, description = "Deleted"),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn delete(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath(key): ApiPath<StatusKey>,
) -> AppResult<StatusCode> {
    statuses::delete(&state, key).await?;
    Ok(StatusCode::NO_CONTENT)
}
