//! Progress report types.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

/// Optional limits on which tasks are counted. Both apply when both are given.
#[derive(Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ProgressQuery {
    /// Only count tasks on this team's boards.
    pub team_id: Option<Uuid>,
    /// Only count tasks on this board.
    pub board_id: Option<Uuid>,
}

/// Task progress for the visible tasks. Subtasks count as tasks.
#[derive(Serialize, ToSchema)]
pub struct ProgressReport {
    pub total: i64,
    pub completed: i64,
    /// Rounded down, so 100 means everything is done.
    pub completion_percent: i64,
    /// Open with a due date before today.
    pub overdue: i64,
    /// Open and due today or in the next 7 days.
    pub due_soon: i64,
    pub by_status: StatusCounts,
    pub by_priority: PriorityCounts,
    pub by_assignee: Vec<AssigneeProgress>,
    /// The last 30 UTC days, oldest first.
    pub daily: Vec<DailyProgress>,
}

/// Tasks in each status.
#[derive(Debug, Default, PartialEq, Serialize, ToSchema)]
pub struct StatusCounts {
    pub todo: i64,
    pub in_progress: i64,
    pub in_review: i64,
    pub done: i64,
}

/// Tasks at each priority.
#[derive(Debug, Default, PartialEq, Serialize, ToSchema)]
pub struct PriorityCounts {
    pub low: i64,
    pub medium: i64,
    pub high: i64,
}

/// Progress of one person.
#[derive(Serialize, FromRow, ToSchema)]
pub struct AssigneeProgress {
    #[schema(example = "jamesbond@example.com")]
    pub email: String,
    #[schema(example = "James Bond")]
    pub full_name: String,
    pub total: i64,
    pub completed: i64,
    pub overdue: i64,
}

/// Tasks created and completed on one UTC day.
#[derive(Serialize, FromRow, ToSchema)]
pub struct DailyProgress {
    pub date: NaiveDate,
    pub created: i64,
    pub completed: i64,
}
