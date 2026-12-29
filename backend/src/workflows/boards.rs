//! Boards and the tasks on them.

use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::{
        board::{
            Board, BoardTasksQuery, BoardTasksResponse, BoardsQuery, BoardsResponse,
            CreateBoardRequest,
        },
        user::CurrentUser,
    },
    repositories::{boards, tasks},
    state::AppState,
};

const MAX_BOARD_TASKS: usize = 500;

/// Lists boards. Staff see only the boards of their own teams.
pub async fn list(
    state: &AppState,
    caller: &CurrentUser,
    query: BoardsQuery,
) -> AppResult<BoardsResponse> {
    let boards = boards::list(&state.db, query.team_id, caller.task_scope()).await?;
    Ok(BoardsResponse { boards })
}

/// Creates a board in a team. The name must be free within the team.
pub async fn create(
    state: &AppState,
    caller: &CurrentUser,
    request: CreateBoardRequest,
) -> AppResult<Board> {
    let name = validation::board_name(&request.name)?;
    Ok(boards::create(&state.db, request.team_id, &name, caller.id).await?)
}

/// Returns a board and its tasks. Staff see only their own tasks.
pub async fn tasks(
    state: &AppState,
    caller: &CurrentUser,
    id: Uuid,
    query: BoardTasksQuery,
) -> AppResult<BoardTasksResponse> {
    let email = query
        .assignee_email
        .as_deref()
        .map(validation::email)
        .transpose()?;
    let scope = caller.task_scope();
    let mut connection = state.db.acquire().await?;
    let board = boards::find(&mut *connection, id, scope)
        .await?
        .ok_or(AppError::NotFound("Board not found."))?;
    // One extra row tells whether the list was cut short.
    let mut tasks = tasks::on_board(
        &mut *connection,
        scope,
        id,
        email.as_deref(),
        query.priority,
        MAX_BOARD_TASKS as i64 + 1,
    )
    .await?;
    let truncated = tasks.len() > MAX_BOARD_TASKS;
    tasks.truncate(MAX_BOARD_TASKS);
    Ok(BoardTasksResponse {
        board,
        tasks,
        truncated,
    })
}
