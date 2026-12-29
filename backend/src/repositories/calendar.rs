//! Calendar and burndown queries.

use chrono::NaiveDate;
use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use super::{tasks::select_tasks, time_entries::entry_minutes};
use crate::models::{
    calendar::{BurndownDay, CalendarDay},
    task::Task,
};

/// The days, people and boards to cover. None means no limit.
pub struct PeriodScope {
    /// Only this person's tasks and time.
    pub user_id: Option<Uuid>,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub team_id: Option<Uuid>,
    pub board_id: Option<Uuid>,
    pub email: Option<String>,
}

/// Returns tasks planned on or finished within the period, earliest first, up to the limit.
pub async fn tasks(db: impl PgExecutor<'_>, scope: &PeriodScope, limit: i64) -> Result<Vec<Task>> {
    sqlx::query_as(select_tasks!(
        "AND ((COALESCE(t.start_date, t.due_date) <= $3
               AND COALESCE(t.due_date, t.start_date) >= $2)
              OR (t.completed_at >= $2::timestamp AT TIME ZONE 'UTC'
                  AND t.completed_at < ($3 + 1)::timestamp AT TIME ZONE 'UTC'))
         AND ($4::uuid IS NULL OR t.board_id IN (SELECT id FROM boards WHERE team_id = $4))
         AND ($5::uuid IS NULL OR t.board_id = $5)
         AND ($6::text IS NULL OR u.email = $6)
         ORDER BY COALESCE(t.start_date, t.due_date, (t.completed_at AT TIME ZONE 'UTC')::date),
                  t.id
         LIMIT $7"
    ))
    .bind(scope.user_id)
    .bind(scope.from)
    .bind(scope.to)
    .bind(scope.team_id)
    .bind(scope.board_id)
    .bind(&scope.email)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Starts a query with `places`, `people` and `covered`, the tasks within the scope.
macro_rules! with_covered {
    ($($rest:expr),+) => {
        concat!(
            "WITH places AS (
                 SELECT id FROM boards
                 WHERE ($4::uuid IS NULL OR team_id = $4) AND ($5::uuid IS NULL OR id = $5)
             ), people AS (
                 SELECT id FROM users
                 WHERE ($1::uuid IS NULL OR id = $1) AND ($6::text IS NULL OR email = $6)
             ), covered AS (
                 SELECT (created_at AT TIME ZONE 'UTC')::date AS added_on,
                        (completed_at AT TIME ZONE 'UTC')::date AS done_on
                 FROM tasks
                 WHERE board_id IN (SELECT id FROM places)
                   AND (($1::uuid IS NULL AND $6::text IS NULL)
                        OR assigned_to_id IN (SELECT id FROM people))
             )",
            $($rest),+
        )
    };
}

/// Returns the days with finished tasks or logged time, in order.
pub async fn days(db: impl PgExecutor<'_>, scope: &PeriodScope) -> Result<Vec<CalendarDay>> {
    sqlx::query_as(with_covered!(
        ", finished AS (
             SELECT done_on AS day, count(*) AS completed
             FROM covered
             WHERE done_on BETWEEN $2 AND $3
             GROUP BY 1
         ), logged AS (
             SELECT e.work_date AS day, sum(",
        entry_minutes!(),
        ") AS minutes
             FROM time_entries e
             JOIN tasks t ON t.id = e.task_id
             WHERE e.work_date BETWEEN $2 AND $3
               AND t.board_id IN (SELECT id FROM places)
               AND e.user_id IN (SELECT id FROM people)
             GROUP BY 1
         )
         SELECT day AS date, COALESCE(completed, 0) AS completed, COALESCE(minutes, 0) AS minutes
         FROM finished FULL JOIN logged USING (day)
         WHERE COALESCE(completed, minutes) > 0
         ORDER BY day"
    ))
    .bind(scope.user_id)
    .bind(scope.from)
    .bind(scope.to)
    .bind(scope.team_id)
    .bind(scope.board_id)
    .bind(&scope.email)
    .fetch_all(db)
    .await
}

/// Returns every day with the tasks still open at its end, and those added and finished on it.
pub async fn burndown(db: impl PgExecutor<'_>, scope: &PeriodScope) -> Result<Vec<BurndownDay>> {
    sqlx::query_as(with_covered!(
        ", opening AS (
             SELECT count(*) AS open
             FROM covered
             WHERE added_on < $2 AND (done_on IS NULL OR done_on >= $2)
         ), changes AS (
             SELECT added_on AS day, 1 AS added, 0 AS completed
             FROM covered WHERE added_on BETWEEN $2 AND $3
             UNION ALL
             SELECT done_on, 0, 1 FROM covered WHERE done_on BETWEEN $2 AND $3
         ), daily AS (
             SELECT $2 + ago AS date, COALESCE(sum(added), 0) AS added,
                    COALESCE(sum(completed), 0) AS completed
             FROM generate_series(0, $3 - $2) AS ago
             LEFT JOIN changes ON changes.day = $2 + ago
             GROUP BY 1
         )
         SELECT date, added, completed,
                (open + sum(added - completed) OVER (ORDER BY date))::bigint AS remaining
         FROM daily CROSS JOIN opening
         ORDER BY date"
    ))
    .bind(scope.user_id)
    .bind(scope.from)
    .bind(scope.to)
    .bind(scope.team_id)
    .bind(scope.board_id)
    .bind(&scope.email)
    .fetch_all(db)
    .await
}
