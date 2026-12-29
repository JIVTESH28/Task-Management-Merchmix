//! Calendar and burndown types.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::task::Task;

/// The period, at most 366 days, and optional filters that all apply together.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PeriodQuery {
    /// First day.
    pub from: NaiveDate,
    /// Last day.
    pub to: NaiveDate,
    /// Only this team's boards.
    pub team_id: Option<Uuid>,
    /// Only this board.
    pub board_id: Option<Uuid>,
    /// Only this person's tasks and time.
    pub assignee_email: Option<String>,
}

/// Work finished and logged on one UTC day.
#[derive(Serialize, FromRow, ToSchema)]
pub struct CalendarDay {
    pub date: NaiveDate,
    pub completed: i64,
    pub minutes: i64,
}

/// Tasks planned or finished in the period, and the days on which something happened.
#[derive(Serialize, ToSchema)]
pub struct CalendarResponse {
    pub tasks: Vec<Task>,
    pub days: Vec<CalendarDay>,
    /// True when more tasks match than are listed.
    pub truncated: bool,
}

/// Open tasks at the end of one UTC day, and what changed that day.
#[derive(Serialize, FromRow, ToSchema)]
pub struct BurndownDay {
    pub date: NaiveDate,
    pub remaining: i64,
    pub added: i64,
    pub completed: i64,
}

/// Every day of the period, in order.
#[derive(Serialize, ToSchema)]
pub struct BurndownResponse {
    pub days: Vec<BurndownDay>,
}
