//! Task history types.

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

/// What changed on a task.
#[derive(Clone, Copy, Debug, Serialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "task_event_kind", rename_all = "snake_case")]
pub enum TaskEventKind {
    Created,
    Status,
    Priority,
    Assignee,
    Dates,
    Details,
}

/// One change to a task with its plain old and new values.
#[derive(Serialize, FromRow, ToSchema)]
pub struct TaskEvent {
    pub id: Uuid,
    pub kind: TaskEventKind,
    #[serde(rename = "from")]
    #[schema(example = "todo")]
    pub from_value: Option<String>,
    #[serde(rename = "to")]
    #[schema(example = "in_progress")]
    pub to_value: Option<String>,
    pub actor_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// A task's newest changes.
#[derive(Serialize, ToSchema)]
pub struct HistoryResponse {
    pub events: Vec<TaskEvent>,
}
