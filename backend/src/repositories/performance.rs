//! Performance queries. Tasks and time are added up separately, then joined.

use chrono::NaiveDate;
use sqlx::{PgExecutor, Result};
use uuid::Uuid;

use super::time_entries::entry_minutes;
use crate::models::performance::{Accomplishment, PersonPerformance, TeamPerformance};

/// The days, person and team to cover. None means no limit.
pub struct PerformanceScope {
    pub user_id: Option<Uuid>,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub team_id: Option<Uuid>,
}

/// Which finished tasks to list, beyond the period, person and team.
pub struct AccomplishmentPage {
    pub email: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

/// Builds a query on `numbers`, which holds task counts and minutes for each key.
///
/// `$1` is the person, `$2` and `$3` the period, and `$4` the team. The two keys name the
/// group of a task `t` and of an entry `e`, both on board `b`.
macro_rules! with_numbers {
    ($task_key:literal, $entry_key:literal, $columns:literal, $rest:literal) => {
        concat!(
            "WITH dated AS (
                 SELECT t.board_id, t.assigned_to_id, t.due_date,
                        (t.completed_at AT TIME ZONE 'UTC')::date AS done_on
                 FROM tasks t
                 WHERE $1::uuid IS NULL OR t.assigned_to_id = $1
             ), work AS (
                 SELECT ",
            $task_key,
            " AS key,
                        count(t.assigned_to_id) AS assigned,
                        count(*) FILTER (WHERE done_on BETWEEN $2 AND $3) AS completed,
                        count(*) FILTER (WHERE done_on BETWEEN $2 AND $3 AND done_on <= due_date)
                            AS on_time,
                        count(*) FILTER (WHERE done_on BETWEEN $2 AND $3 AND done_on > due_date)
                            AS late,
                        count(*) FILTER (WHERE done_on IS NULL
                                         AND due_date < (now() AT TIME ZONE 'UTC')::date) AS overdue
                 FROM dated t
                 JOIN boards b ON b.id = t.board_id
                 WHERE $4::uuid IS NULL OR b.team_id = $4
                 GROUP BY 1
             ), logged AS (
                 SELECT ",
            $entry_key,
            " AS key, sum(",
            entry_minutes!(),
            ") AS minutes
                 FROM time_entries e
                 JOIN tasks t ON t.id = e.task_id
                 JOIN boards b ON b.id = t.board_id
                 WHERE e.work_date BETWEEN $2 AND $3
                   AND ($1::uuid IS NULL OR e.user_id = $1)
                   AND ($4::uuid IS NULL OR b.team_id = $4)
                 GROUP BY 1
             ), numbers AS (
                 SELECT * FROM work FULL JOIN logged USING (key)
             )
             SELECT ",
            $columns,
            ", COALESCE(assigned, 0) AS assigned, COALESCE(completed, 0) AS completed,
                 COALESCE(on_time, 0) AS on_time, COALESCE(late, 0) AS late,
                 COALESCE(overdue, 0) AS overdue, COALESCE(minutes, 0) AS minutes ",
            $rest
        )
    };
}

/// Returns numbers for each team, by name. With a person, only their teams and own numbers.
pub async fn teams(
    db: impl PgExecutor<'_>,
    scope: &PerformanceScope,
) -> Result<Vec<TeamPerformance>> {
    sqlx::query_as(with_numbers!(
        "b.team_id",
        "b.team_id",
        "team.id, team.name,
         CASE WHEN $1::uuid IS NULL THEN
             (SELECT count(*) FROM team_members m WHERE m.team_id = team.id) END AS members",
        "FROM teams team
         LEFT JOIN numbers ON numbers.key = team.id
         WHERE ($4::uuid IS NULL OR team.id = $4)
           AND ($1::uuid IS NULL
                OR team.id IN (SELECT team_id FROM team_members WHERE user_id = $1))
         ORDER BY team.name, team.id"
    ))
    .bind(scope.user_id)
    .bind(scope.from)
    .bind(scope.to)
    .bind(scope.team_id)
    .fetch_all(db)
    .await
}

/// Returns numbers for each person once, by name. With a team, only its members.
pub async fn people(
    db: impl PgExecutor<'_>,
    scope: &PerformanceScope,
) -> Result<Vec<PersonPerformance>> {
    sqlx::query_as(with_numbers!(
        "t.assigned_to_id",
        "e.user_id",
        "u.email, u.full_name",
        "FROM users u
         LEFT JOIN numbers ON numbers.key = u.id
         WHERE ($1::uuid IS NULL OR u.id = $1)
           AND ($4::uuid IS NULL
                OR u.id IN (SELECT user_id FROM team_members WHERE team_id = $4))
         ORDER BY u.full_name, u.id"
    ))
    .bind(scope.user_id)
    .bind(scope.from)
    .bind(scope.to)
    .bind(scope.team_id)
    .fetch_all(db)
    .await
}

/// Builds a query on finished tasks `t` with board `b`, team `team` and assignee `u`.
macro_rules! finished_tasks {
    ($columns:expr, $tail:literal) => {
        concat!(
            "SELECT ",
            $columns,
            " FROM tasks t
              JOIN boards b ON b.id = t.board_id
              JOIN teams team ON team.id = b.team_id
              LEFT JOIN users u ON u.id = t.assigned_to_id
              WHERE ($1::uuid IS NULL OR t.assigned_to_id = $1)
                AND t.completed_at >= $2::timestamp AT TIME ZONE 'UTC'
                AND t.completed_at < ($3 + 1)::timestamp AT TIME ZONE 'UTC'
                AND ($4::uuid IS NULL OR b.team_id = $4)
                AND ($5::text IS NULL OR u.email = $5) ",
            $tail
        )
    };
}

/// Returns one page of finished tasks, newest first. With a person, minutes are only theirs.
pub async fn accomplishments(
    db: impl PgExecutor<'_>,
    scope: &PerformanceScope,
    page: &AccomplishmentPage,
) -> Result<Vec<Accomplishment>> {
    sqlx::query_as(finished_tasks!(
        concat!(
            "t.id, t.title, t.status, u.full_name AS assigned_to_name, t.due_date,
             team.name AS team_name, b.name AS board_name, t.completed_at,
             (t.completed_at AT TIME ZONE 'UTC')::date <= t.due_date AS on_time,
             (SELECT COALESCE(sum(",
            entry_minutes!(),
            "), 0) FROM time_entries e
              WHERE e.task_id = t.id AND ($1::uuid IS NULL OR e.user_id = $1)) AS minutes"
        ),
        "ORDER BY t.completed_at DESC, t.id LIMIT $6 OFFSET $7"
    ))
    .bind(scope.user_id)
    .bind(scope.from)
    .bind(scope.to)
    .bind(scope.team_id)
    .bind(&page.email)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(db)
    .await
}

/// Counts the finished tasks across all pages.
pub async fn count_accomplishments(
    db: impl PgExecutor<'_>,
    scope: &PerformanceScope,
    page: &AccomplishmentPage,
) -> Result<i64> {
    sqlx::query_scalar(finished_tasks!("count(*)", ""))
        .bind(scope.user_id)
        .bind(scope.from)
        .bind(scope.to)
        .bind(scope.team_id)
        .bind(&page.email)
        .fetch_one(db)
        .await
}
