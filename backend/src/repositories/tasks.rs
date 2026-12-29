//! Task queries.
//!
//! A `scope` of None covers every task. A user ID covers only tasks assigned to that user.

use chrono::NaiveDate;
use sqlx::{FromRow, PgExecutor, Result};
use uuid::Uuid;

use super::columns::STEP;
use crate::models::{
    status::StatusKey,
    task::{AssignedTask, Task, TaskPriority, TaskRef},
};

/// Cleaned values for a new task.
pub struct NewTask {
    pub title: String,
    pub description: String,
    pub status: StatusKey,
    pub priority: TaskPriority,
    pub created_by_id: Uuid,
    pub board_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
}

/// Cleaned changes. None keeps the stored value, and an inner None clears it.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskChanges {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<StatusKey>,
    pub priority: Option<TaskPriority>,
    pub start_date: Option<Option<NaiveDate>>,
    pub due_date: Option<Option<NaiveDate>>,
    pub parent_id: Option<Option<Uuid>>,
}

/// Where a task sits: its board, its parent and its assignee.
#[derive(FromRow)]
pub struct TaskPlace {
    pub id: Uuid,
    pub board_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub assigned_to_id: Option<Uuid>,
}

/// Builds a query for full tasks. `$1` is the scope, which also filters parents and counts.
macro_rules! select_tasks {
    ($tail:literal) => {
        concat!(
            "SELECT t.id, t.title, t.description, t.status, t.priority,
                    u.email AS assigned_to, u.full_name AS assigned_to_name,
                    t.board_id, parent.id AS parent_id, t.start_date, t.due_date,
                    t.completed_at, t.position, s.subtask_count, s.subtasks_done,
                    t.created_at, t.updated_at
             FROM tasks t
             JOIN statuses st ON st.key = t.status
             LEFT JOIN users u ON u.id = t.assigned_to_id
             LEFT JOIN tasks parent ON parent.id = t.parent_id
                 AND ($1::uuid IS NULL OR parent.assigned_to_id = $1)
             CROSS JOIN LATERAL (
                 SELECT count(*) AS subtask_count,
                        count(*) FILTER (WHERE cs.category = 'done') AS subtasks_done
                 FROM tasks c
                 JOIN statuses cs ON cs.key = c.status
                 WHERE c.parent_id = t.id AND ($1::uuid IS NULL OR c.assigned_to_id = $1)
             ) s
             WHERE ($1::uuid IS NULL OR t.assigned_to_id = $1) ",
            $tail
        )
    };
}
pub(super) use select_tasks;

/// Stores an unassigned task at the end of its column and returns its ID.
pub async fn create(db: impl PgExecutor<'_>, task: &NewTask) -> Result<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO tasks (title, description, status, priority, created_by_id, board_id,
                            parent_id, start_date, due_date, completed_at, position)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9,
                 (SELECT now() FROM statuses WHERE key = $3 AND category = 'done'),
                 COALESCE(
                     (SELECT max(position) + $10 FROM tasks WHERE board_id = $6 AND status = $3),
                     0))
         RETURNING id",
    )
    .bind(&task.title)
    .bind(&task.description)
    .bind(&task.status)
    .bind(task.priority)
    .bind(task.created_by_id)
    .bind(task.board_id)
    .bind(task.parent_id)
    .bind(task.start_date)
    .bind(task.due_date)
    .bind(STEP)
    .fetch_one(db)
    .await
}

/// Returns the full task, if it exists in the scope.
pub async fn find(db: impl PgExecutor<'_>, scope: Option<Uuid>, id: Uuid) -> Result<Option<Task>> {
    sqlx::query_as(select_tasks!("AND t.id = $2"))
        .bind(scope)
        .bind(id)
        .fetch_optional(db)
        .await
}

/// Returns the full tasks with these IDs, newest first.
pub async fn find_many(db: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<Vec<Task>> {
    sqlx::query_as(select_tasks!(
        "AND t.id = ANY($2) ORDER BY t.created_at DESC, t.id"
    ))
    .bind(None::<Uuid>)
    .bind(ids)
    .fetch_all(db)
    .await
}

/// Returns one page of all tasks, newest first.
pub async fn page(db: impl PgExecutor<'_>, limit: i64, offset: i64) -> Result<Vec<Task>> {
    sqlx::query_as(select_tasks!(
        "ORDER BY t.created_at DESC, t.id LIMIT $2 OFFSET $3"
    ))
    .bind(None::<Uuid>)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Returns a board's tasks by status and position, with optional filters.
pub async fn on_board(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    board_id: Uuid,
    assignee_email: Option<&str>,
    priority: Option<TaskPriority>,
    limit: i64,
) -> Result<Vec<Task>> {
    sqlx::query_as(select_tasks!(
        "AND t.board_id = $2
         AND ($3::text IS NULL OR u.email = $3)
         AND ($4::task_priority IS NULL OR t.priority = $4)
         ORDER BY st.position, t.position, t.id
         LIMIT $5"
    ))
    .bind(scope)
    .bind(board_id)
    .bind(assignee_email)
    .bind(priority)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Counts all tasks.
pub async fn count(db: impl PgExecutor<'_>) -> Result<i64> {
    sqlx::query_scalar("SELECT count(*) FROM tasks")
        .fetch_one(db)
        .await
}

/// Returns the tasks assigned to the user, newest first.
pub async fn assigned_to(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<Vec<AssignedTask>> {
    sqlx::query_as(
        "SELECT t.id, t.title, t.status, t.priority, u.email AS assigned_to
         FROM tasks t
         JOIN users u ON u.id = t.assigned_to_id
         WHERE t.assigned_to_id = $1
         ORDER BY t.created_at DESC, t.id",
    )
    .bind(user_id)
    .fetch_all(db)
    .await
}

/// Returns the short form of one task, if it exists in the scope.
pub async fn find_ref(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    id: Uuid,
) -> Result<Option<TaskRef>> {
    sqlx::query_as(
        "SELECT t.id, t.title, t.status, u.full_name AS assigned_to_name, t.due_date
         FROM tasks t
         LEFT JOIN users u ON u.id = t.assigned_to_id
         WHERE t.id = $2 AND ($1::uuid IS NULL OR t.assigned_to_id = $1)",
    )
    .bind(scope)
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Returns the short form of a task's subtasks in the scope, oldest first.
pub async fn subtasks(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    parent_id: Uuid,
) -> Result<Vec<TaskRef>> {
    sqlx::query_as(
        "SELECT t.id, t.title, t.status, u.full_name AS assigned_to_name, t.due_date
         FROM tasks t
         LEFT JOIN users u ON u.id = t.assigned_to_id
         WHERE t.parent_id = $2 AND ($1::uuid IS NULL OR t.assigned_to_id = $1)
         ORDER BY t.created_at, t.id",
    )
    .bind(scope)
    .bind(parent_id)
    .fetch_all(db)
    .await
}

/// Returns where the task sits, if it exists in the scope.
pub async fn place(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    id: Uuid,
) -> Result<Option<TaskPlace>> {
    sqlx::query_as(
        "SELECT id, board_id, parent_id, assigned_to_id FROM tasks
         WHERE id = $2 AND ($1::uuid IS NULL OR assigned_to_id = $1)",
    )
    .bind(scope)
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Reports whether the task has subtasks.
pub async fn has_subtasks(db: impl PgExecutor<'_>, id: Uuid) -> Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM tasks WHERE parent_id = $1)")
        .bind(id)
        .fetch_one(db)
        .await
}

/// Applies the changes and reports whether a task in the scope matched.
///
/// A new status puts the task at the end of its new column.
pub async fn update(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    id: Uuid,
    changes: &TaskChanges,
) -> Result<bool> {
    let result = sqlx::query(
        "UPDATE tasks t
         SET title = COALESCE($3, title),
             description = COALESCE($4, description),
             status = COALESCE($5, status),
             priority = COALESCE($6, priority),
             start_date = CASE WHEN $7 THEN $8 ELSE start_date END,
             due_date = CASE WHEN $9 THEN $10 ELSE due_date END,
             parent_id = CASE WHEN $11 THEN $12 ELSE parent_id END,
             completed_at = (SELECT COALESCE(t.completed_at, now()) FROM statuses s
                             WHERE s.key = COALESCE($5, t.status) AND s.category = 'done'),
             position = CASE WHEN COALESCE($5, status) = status THEN position
                             ELSE COALESCE(
                                 (SELECT max(o.position) + $13 FROM tasks o
                                  WHERE o.board_id = t.board_id AND o.status = $5),
                                 0) END,
             updated_at = now()
         WHERE id = $2 AND ($1::uuid IS NULL OR assigned_to_id = $1)",
    )
    .bind(scope)
    .bind(id)
    .bind(&changes.title)
    .bind(&changes.description)
    .bind(&changes.status)
    .bind(changes.priority)
    .bind(changes.start_date.is_some())
    .bind(changes.start_date.flatten())
    .bind(changes.due_date.is_some())
    .bind(changes.due_date.flatten())
    .bind(changes.parent_id.is_some())
    .bind(changes.parent_id.flatten())
    .bind(STEP)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Puts the task at a position in a column. Reports whether a task in the scope matched.
pub async fn put(
    db: impl PgExecutor<'_>,
    scope: Option<Uuid>,
    id: Uuid,
    status: &StatusKey,
    position: f64,
) -> Result<bool> {
    let result = sqlx::query(
        "UPDATE tasks t
         SET status = $3,
             position = $4,
             completed_at = (SELECT COALESCE(t.completed_at, now()) FROM statuses s
                             WHERE s.key = $3 AND s.category = 'done'),
             updated_at = now()
         WHERE id = $2 AND ($1::uuid IS NULL OR assigned_to_id = $1)",
    )
    .bind(scope)
    .bind(id)
    .bind(status)
    .bind(position)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Locks the tasks and returns where they sit. Unknown IDs are left out.
pub async fn lock(db: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<Vec<TaskPlace>> {
    // A fixed lock order stops overlapping transactions from deadlocking.
    sqlx::query_as(
        "SELECT id, board_id, parent_id, assigned_to_id FROM tasks
         WHERE id = ANY($1) ORDER BY id FOR NO KEY UPDATE",
    )
    .bind(ids)
    .fetch_all(db)
    .await
}

/// Locks a task and its subtasks for deletion and returns where they sit.
pub async fn lock_family(db: impl PgExecutor<'_>, id: Uuid) -> Result<Vec<TaskPlace>> {
    sqlx::query_as(
        "SELECT id, board_id, parent_id, assigned_to_id FROM tasks
         WHERE id = $1 OR parent_id = $1 ORDER BY id FOR UPDATE",
    )
    .bind(id)
    .fetch_all(db)
    .await
}

/// Assigns the tasks to the user.
pub async fn assign(db: impl PgExecutor<'_>, ids: &[Uuid], user_id: Uuid) -> Result<()> {
    sqlx::query("UPDATE tasks SET assigned_to_id = $2, updated_at = now() WHERE id = ANY($1)")
        .bind(ids)
        .bind(user_id)
        .execute(db)
        .await?;
    Ok(())
}

/// Deletes the task and, through foreign keys, its subtasks, links and notifications.
pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> Result<()> {
    sqlx::query("DELETE FROM tasks WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}
