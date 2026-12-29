//! Progress report queries. Each one aggregates in Postgres and returns a bounded number of rows,
//! apart from one row per assignee.

use sqlx::{FromRow, PgExecutor, PgPool, Postgres, Result, Transaction};
use uuid::Uuid;

use crate::models::{
    reports::{AssigneeProgress, DailyProgress},
    status::StatusKey,
    task::TaskPriority,
};

/// Which tasks to count. None means no limit.
#[derive(Clone, Copy)]
pub struct Scope {
    pub assignee_id: Option<Uuid>,
    pub team_id: Option<Uuid>,
    pub board_id: Option<Uuid>,
}

/// Counts for one combination of status and priority. An empty status has no priority.
#[derive(FromRow)]
pub struct TaskGroup {
    pub status: StatusKey,
    pub done: bool,
    pub priority: Option<TaskPriority>,
    pub total: i64,
    pub overdue: i64,
    pub due_soon: i64,
}

/// Starts a query with `today` in UTC and `scoped`, the tasks matching binds $1 to $3.
macro_rules! with_scope {
    ($rest:literal) => {
        concat!(
            "WITH today AS (SELECT (now() AT TIME ZONE 'UTC')::date AS day),
             scoped AS (
                 SELECT t.assigned_to_id, t.status, t.priority, t.due_date, t.created_at,
                        t.completed_at, st.category <> 'done' AS open
                 FROM tasks t
                 JOIN statuses st ON st.key = t.status
                 WHERE ($1::uuid IS NULL OR t.assigned_to_id = $1)
                   AND ($2::uuid IS NULL
                        OR t.board_id IN (SELECT id FROM boards WHERE team_id = $2))
                   AND ($3::uuid IS NULL OR t.board_id = $3)
             )",
            $rest
        )
    };
}

/// Opens a read-only transaction in which every query sees the same data.
pub async fn begin_snapshot(db: &PgPool) -> Result<Transaction<'static, Postgres>> {
    db.begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .await
}

/// Reports whether the board exists within the scope's team, if one is set.
///
/// With `member_id`, that user must also belong to the board's team.
pub async fn board_is_visible(
    db: impl PgExecutor<'_>,
    board_id: Uuid,
    team_id: Option<Uuid>,
    member_id: Option<Uuid>,
) -> Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM boards b
             WHERE b.id = $1
               AND ($2::uuid IS NULL OR b.team_id = $2)
               AND ($3::uuid IS NULL OR EXISTS (
                   SELECT 1 FROM team_members m WHERE m.team_id = b.team_id AND m.user_id = $3
               ))
         )",
    )
    .bind(board_id)
    .bind(team_id)
    .bind(member_id)
    .fetch_one(db)
    .await
}

/// Counts tasks for each status and priority in use, with one empty row for an unused status.
pub async fn groups(db: impl PgExecutor<'_>, scope: Scope) -> Result<Vec<TaskGroup>> {
    sqlx::query_as(with_scope!(
        "SELECT s.key AS status, s.category = 'done' AS done, scoped.priority,
                count(scoped.status) AS total,
                count(*) FILTER (WHERE open AND due_date < today.day) AS overdue,
                count(*) FILTER (WHERE open AND due_date BETWEEN today.day AND today.day + 7)
                    AS due_soon
         FROM statuses s
         CROSS JOIN today
         LEFT JOIN scoped ON scoped.status = s.key
         GROUP BY s.key, scoped.priority"
    ))
    .bind(scope.assignee_id)
    .bind(scope.team_id)
    .bind(scope.board_id)
    .fetch_all(db)
    .await
}

/// Counts tasks for each person who has any, ordered by name.
pub async fn assignees(db: impl PgExecutor<'_>, scope: Scope) -> Result<Vec<AssigneeProgress>> {
    sqlx::query_as(with_scope!(
        "SELECT u.email, u.full_name, count(*) AS total,
                count(*) FILTER (WHERE NOT open) AS completed,
                count(*) FILTER (WHERE open AND due_date < today.day) AS overdue
         FROM scoped
         CROSS JOIN today
         JOIN users u ON u.id = scoped.assigned_to_id
         GROUP BY u.id
         ORDER BY u.full_name, u.id"
    ))
    .bind(scope.assignee_id)
    .bind(scope.team_id)
    .bind(scope.board_id)
    .fetch_all(db)
    .await
}

/// Counts tasks created and completed on each of the last 30 UTC days, oldest first.
pub async fn daily(db: impl PgExecutor<'_>, scope: Scope) -> Result<Vec<DailyProgress>> {
    sqlx::query_as(with_scope!(
        ", events AS (
             SELECT (created_at AT TIME ZONE 'UTC')::date AS day, 1 AS created, 0 AS completed
             FROM scoped
             WHERE created_at >= now() - interval '31 days'
             UNION ALL
             SELECT (completed_at AT TIME ZONE 'UTC')::date, 0, 1
             FROM scoped
             WHERE completed_at >= now() - interval '31 days'
         )
         SELECT days.day AS date,
                COALESCE(sum(created), 0) AS created,
                COALESCE(sum(completed), 0) AS completed
         FROM (SELECT today.day - ago AS day
               FROM today CROSS JOIN generate_series(0, 29) AS ago) days
         LEFT JOIN events ON events.day = days.day
         GROUP BY days.day
         ORDER BY days.day"
    ))
    .bind(scope.assignee_id)
    .bind(scope.team_id)
    .bind(scope.board_id)
    .fetch_all(db)
    .await
}
