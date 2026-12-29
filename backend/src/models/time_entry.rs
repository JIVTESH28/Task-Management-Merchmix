//! Time tracking types.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

/// How an entry was made.
#[derive(Clone, Copy, Debug, Serialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "time_source", rename_all = "snake_case")]
pub enum TimeSource {
    Timer,
    Manual,
}

/// Time spent on a task. `minutes` is null while the timer is running.
#[derive(Serialize, FromRow, ToSchema)]
pub struct TimeEntry {
    pub id: Uuid,
    pub task_id: Uuid,
    pub task_title: String,
    #[schema(example = "James Bond")]
    pub user_name: String,
    pub source: TimeSource,
    pub work_date: NaiveDate,
    pub started_at: Option<DateTime<Utc>>,
    pub minutes: Option<i32>,
    pub note: String,
    pub created_at: DateTime<Utc>,
}

/// The caller's running timer, if any.
#[derive(Serialize, ToSchema)]
pub struct TimerResponse {
    pub entry: Option<TimeEntry>,
}

/// What was done while the timer ran.
#[derive(Deserialize, ToSchema)]
pub struct StopTimerRequest {
    #[schema(max_length = 500)]
    pub note: Option<String>,
}

/// Time to log by hand.
#[derive(Deserialize, ToSchema)]
pub struct LogTimeRequest {
    pub work_date: NaiveDate,
    #[schema(minimum = 1, maximum = 1440)]
    pub minutes: i32,
    #[schema(max_length = 500)]
    pub note: Option<String>,
}

/// A task's newest entries and the minutes of all its finished ones.
#[derive(Serialize, ToSchema)]
pub struct TaskTimeResponse {
    pub entries: Vec<TimeEntry>,
    pub total_minutes: i64,
}
