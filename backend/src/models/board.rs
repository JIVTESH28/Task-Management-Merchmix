//! Board types.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::task::{Task, TaskPriority};

/// A board and the team it belongs to.
#[derive(Serialize, FromRow, ToSchema)]
pub struct Board {
    pub id: Uuid,
    pub team_id: Uuid,
    pub team_name: String,
    pub name: String,
}

/// Body listing boards.
#[derive(Serialize, ToSchema)]
pub struct BoardsResponse {
    pub boards: Vec<Board>,
}

/// Optional team filter.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct BoardsQuery {
    /// Only boards of this team.
    pub team_id: Option<Uuid>,
}

/// Team and name of a new board.
#[derive(Deserialize, ToSchema)]
pub struct CreateBoardRequest {
    pub team_id: Uuid,
    #[schema(example = "Launch", max_length = 100)]
    pub name: String,
}

/// Optional filters for the tasks on a board.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct BoardTasksQuery {
    /// Only tasks assigned to this address.
    pub assignee_email: Option<String>,
    /// Only tasks with this priority.
    pub priority: Option<TaskPriority>,
}

/// A board with its tasks, ordered by status and position.
#[derive(Serialize, ToSchema)]
pub struct BoardTasksResponse {
    pub board: Board,
    pub tasks: Vec<Task>,
    /// True when more tasks match than are listed.
    pub truncated: bool,
}
