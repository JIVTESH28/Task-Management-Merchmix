//! Board routes.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{
    error::{AppResult, ErrorBody},
    extractors::{AdminUser, ApiJson, ApiPath, ApiQuery},
    models::{
        board::{
            Board, BoardTasksQuery, BoardTasksResponse, BoardsQuery, BoardsResponse,
            CreateBoardRequest,
        },
        user::CurrentUser,
    },
    state::AppState,
    workflows::boards,
};

/// Lists boards. Staff see the boards of their own teams.
#[utoipa::path(get, path = "/boards", tag = "boards", security(("bearer" = [])),
    params(BoardsQuery), responses(
    (status = 200, body = BoardsResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiQuery(query): ApiQuery<BoardsQuery>,
) -> AppResult<Json<BoardsResponse>> {
    boards::list(&state, &caller, query).await.map(Json)
}

/// Creates a board in a team. Admin only.
#[utoipa::path(post, path = "/boards", tag = "boards", security(("bearer" = [])),
    request_body = CreateBoardRequest, responses(
    (status = 201, body = Board),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn create(
    State(state): State<AppState>,
    AdminUser(caller): AdminUser,
    ApiJson(request): ApiJson<CreateBoardRequest>,
) -> AppResult<(StatusCode, Json<Board>)> {
    let board = boards::create(&state, &caller, request).await?;
    Ok((StatusCode::CREATED, Json(board)))
}

/// Lists a board's tasks by status and position. Staff see only their own tasks.
#[utoipa::path(get, path = "/boards/{id}/tasks", tag = "boards", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Board ID"), BoardTasksQuery), responses(
    (status = 200, body = BoardTasksResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn tasks(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiQuery(query): ApiQuery<BoardTasksQuery>,
) -> AppResult<Json<BoardTasksResponse>> {
    boards::tasks(&state, &caller, id, query).await.map(Json)
}
