//! Performance and accomplishment types.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::task::TaskRef;

/// The period, at most 366 days, and an optional team.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PerformanceQuery {
    /// First day.
    pub from: NaiveDate,
    /// Last day.
    pub to: NaiveDate,
    /// Only this team's members and boards.
    pub team_id: Option<Uuid>,
}

/// Counts for a team or a person. `assigned` and `overdue` are as of now, the rest is for the period.
#[derive(Serialize, FromRow, ToSchema)]
pub struct PerformanceNumbers {
    pub assigned: i64,
    pub completed: i64,
    /// Finished on or before the due date.
    pub on_time: i64,
    /// Finished after the due date.
    pub late: i64,
    pub overdue: i64,
    pub minutes: i64,
}

/// Numbers for one team. For staff they are the caller's own, and `members` is null.
#[derive(Serialize, FromRow, ToSchema)]
pub struct TeamPerformance {
    pub id: Uuid,
    pub name: String,
    pub members: Option<i64>,
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub numbers: PerformanceNumbers,
}

/// Numbers for one person.
#[derive(Serialize, FromRow, ToSchema)]
pub struct PersonPerformance {
    #[schema(example = "jamesbond@example.com")]
    pub email: String,
    #[schema(example = "James Bond")]
    pub full_name: String,
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub numbers: PerformanceNumbers,
}

/// Performance of teams and people.
#[derive(Serialize, ToSchema)]
pub struct PerformanceResponse {
    pub teams: Vec<TeamPerformance>,
    pub people: Vec<PersonPerformance>,
}

/// The period, optional filters and the page.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AccomplishmentsQuery {
    /// First day.
    pub from: NaiveDate,
    /// Last day.
    pub to: NaiveDate,
    /// Only this team's boards.
    pub team_id: Option<Uuid>,
    /// Only tasks assigned to this address.
    pub assignee_email: Option<String>,
    /// Page size, 1 to 100. Default 50.
    #[param(minimum = 1, maximum = 100, default = 50)]
    pub limit: Option<i64>,
    /// Rows to skip. Default 0.
    #[param(minimum = 0, default = 0)]
    pub offset: Option<i64>,
}

/// A finished task.
#[derive(Serialize, FromRow, ToSchema)]
pub struct Accomplishment {
    #[sqlx(flatten)]
    pub task: TaskRef,
    pub team_name: String,
    pub board_name: String,
    pub completed_at: DateTime<Utc>,
    /// Null when the task has no due date.
    pub on_time: Option<bool>,
    /// All time logged on the task. For staff, only their own.
    pub minutes: i64,
}

/// One page of finished tasks and the total across all pages.
#[derive(Serialize, ToSchema)]
pub struct AccomplishmentsResponse {
    pub items: Vec<Accomplishment>,
    pub total: i64,
}
