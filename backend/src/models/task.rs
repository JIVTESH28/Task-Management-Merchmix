//! Task types.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{link::TaskLink, user::Role};

/// Progress of a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "task_status", rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    InReview,
    Done,
}

/// Urgency of a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "task_priority", rename_all = "snake_case")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

/// A full task. `assigned_to` is the assignee's email.
///
/// For staff, `parent_id` and the subtask counts cover only tasks assigned to them.
#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    #[schema(example = "jamesbond@example.com")]
    pub assigned_to: Option<String>,
    #[schema(example = "James Bond")]
    pub assigned_to_name: Option<String>,
    pub board_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub position: f64,
    pub subtask_count: i64,
    pub subtasks_done: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The short form of a related task.
#[derive(Serialize, FromRow, ToSchema)]
pub struct TaskRef {
    pub id: Uuid,
    pub title: String,
    pub status: TaskStatus,
    pub assigned_to_name: Option<String>,
    pub due_date: Option<NaiveDate>,
}

/// A task with its relatives. Staff get only the relatives assigned to them.
#[derive(Serialize, ToSchema)]
pub struct TaskDetailResponse {
    pub task: Task,
    pub parent: Option<TaskRef>,
    pub subtasks: Vec<TaskRef>,
    pub links: Vec<TaskLink>,
}

/// A task as listed in view-my-tasks. This is also the cached form.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AssignedTask {
    pub id: Uuid,
    pub title: String,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    #[schema(example = "jamesbond@example.com")]
    pub assigned_to: String,
}

/// Fields for a new task. Status defaults to todo and priority to medium.
///
/// Without `board_id`, a subtask goes to its parent's board and other tasks to General.
#[derive(Deserialize, ToSchema)]
pub struct CreateTaskRequest {
    #[schema(example = "Prepare the briefing", max_length = 200)]
    pub title: String,
    #[schema(max_length = 5000)]
    pub description: Option<String>,
    pub priority: Option<TaskPriority>,
    pub status: Option<TaskStatus>,
    pub board_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
}

/// Fields to change. Missing fields stay as they are. Null clears a date or the parent.
#[derive(Deserialize, ToSchema)]
pub struct UpdateTaskRequest {
    #[schema(max_length = 200)]
    pub title: Option<String>,
    #[schema(max_length = 5000)]
    pub description: Option<String>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<NaiveDate>)]
    pub start_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<NaiveDate>)]
    pub due_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<Uuid>)]
    pub parent_id: Option<Option<Uuid>>,
}

/// Wraps a field that is in the body, so an explicit null differs from a missing field.
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer).map(Some)
}

/// Where to put a task: its column and the tasks around it.
#[derive(Deserialize, ToSchema)]
pub struct MoveTaskRequest {
    pub status: TaskStatus,
    /// The task directly below.
    pub before_id: Option<Uuid>,
    /// The task directly above. It decides when both are given.
    pub after_id: Option<Uuid>,
}

/// Tasks to give to one user.
#[derive(Deserialize, ToSchema)]
pub struct AssignTasksRequest {
    #[schema(min_items = 1, max_items = 100)]
    pub task_ids: Vec<Uuid>,
    #[schema(example = "jamesbond@example.com")]
    pub assignee_email: String,
}

/// The assigned tasks and how many there are.
#[derive(Serialize, ToSchema)]
pub struct AssignTasksResponse {
    pub tasks: Vec<Task>,
    pub assigned_count: usize,
}

/// Page selection for the task list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TaskPageQuery {
    /// Page size, 1 to 100. Default 50.
    #[param(minimum = 1, maximum = 100, default = 50)]
    pub limit: Option<i64>,
    /// Rows to skip. Default 0.
    #[param(minimum = 0, default = 0)]
    pub offset: Option<i64>,
}

/// One page of tasks and the total across all pages.
#[derive(Serialize, ToSchema)]
pub struct TaskPageResponse {
    pub tasks: Vec<Task>,
    pub total: i64,
}

/// The caller's tasks with cache information.
#[derive(Serialize, ToSchema)]
pub struct MyTasksResponse {
    pub user: TaskOwner,
    pub tasks: Vec<AssignedTask>,
    pub summary: TaskSummary,
    pub cache: CacheInfo,
}

/// Whose tasks are listed.
#[derive(Serialize, ToSchema)]
pub struct TaskOwner {
    #[schema(example = "jamesbond@example.com")]
    pub email: String,
    pub role: Role,
}

/// Totals for the listed tasks.
#[derive(Serialize, ToSchema)]
pub struct TaskSummary {
    pub total_assigned_tasks: usize,
}

/// Whether the list came from the cache.
#[derive(Serialize, ToSchema)]
pub struct CacheInfo {
    pub hit: bool,
}
