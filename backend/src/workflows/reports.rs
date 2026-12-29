//! Progress reports built from grouped counts.

use super::teams::TEAM_NOT_FOUND;
use crate::{
    error::{AppError, AppResult},
    models::{
        reports::{
            AssigneeProgress, DailyProgress, PriorityCounts, ProgressQuery, ProgressReport,
            StatusCounts,
        },
        task::{TaskPriority, TaskStatus},
        user::CurrentUser,
    },
    repositories::{
        reports::{self, Scope, TaskGroup},
        teams,
    },
    state::AppState,
};

/// Returns task progress. Staff get only their own tasks, within teams they belong to.
pub async fn progress(
    state: &AppState,
    caller: &CurrentUser,
    query: ProgressQuery,
) -> AppResult<ProgressReport> {
    let scope = Scope {
        assignee_id: caller.task_scope(),
        team_id: query.team_id,
        board_id: query.board_id,
    };
    // One snapshot keeps the totals and the breakdowns consistent with each other.
    let mut transaction = reports::begin_snapshot(&state.db).await?;
    check_access(&mut transaction, scope).await?;
    let groups = reports::groups(&mut *transaction, scope).await?;
    let assignees = reports::assignees(&mut *transaction, scope).await?;
    let daily = reports::daily(&mut *transaction, scope).await?;
    transaction.commit().await?;
    Ok(build(&groups, assignees, daily))
}

/// Fails with 404 when the requested team or board is unknown or hidden from the caller.
async fn check_access(connection: &mut sqlx::PgConnection, scope: Scope) -> AppResult<()> {
    let member_id = scope.assignee_id;
    if let Some(team_id) = scope.team_id
        && !teams::is_visible(&mut *connection, team_id, member_id).await?
    {
        return Err(TEAM_NOT_FOUND);
    }
    if let Some(board_id) = scope.board_id
        && !reports::board_is_visible(&mut *connection, board_id, scope.team_id, member_id).await?
    {
        return Err(AppError::NotFound("Board not found."));
    }
    Ok(())
}

/// Adds the groups up into totals and breakdowns. Statuses and priorities not in use stay zero.
fn build(
    groups: &[TaskGroup],
    by_assignee: Vec<AssigneeProgress>,
    daily: Vec<DailyProgress>,
) -> ProgressReport {
    let sum = |count: fn(&TaskGroup) -> i64| groups.iter().map(count).sum::<i64>();
    let by_status = count_statuses(groups);
    let total = sum(|group| group.total);
    ProgressReport {
        total,
        completed: by_status.done,
        completion_percent: percent(by_status.done, total),
        overdue: sum(|group| group.overdue),
        due_soon: sum(|group| group.due_soon),
        by_priority: count_priorities(groups),
        by_status,
        by_assignee,
        daily,
    }
}

/// Returns the number of tasks in each status.
fn count_statuses(groups: &[TaskGroup]) -> StatusCounts {
    let mut counts = StatusCounts::default();
    for group in groups {
        *match group.status {
            TaskStatus::Todo => &mut counts.todo,
            TaskStatus::InProgress => &mut counts.in_progress,
            TaskStatus::InReview => &mut counts.in_review,
            TaskStatus::Done => &mut counts.done,
        } += group.total;
    }
    counts
}

/// Returns the number of tasks at each priority.
fn count_priorities(groups: &[TaskGroup]) -> PriorityCounts {
    let mut counts = PriorityCounts::default();
    for group in groups {
        *match group.priority {
            TaskPriority::Low => &mut counts.low,
            TaskPriority::Medium => &mut counts.medium,
            TaskPriority::High => &mut counts.high,
        } += group.total;
    }
    counts
}

/// Returns part as a percentage of total, rounded down. An empty total gives 0.
fn percent(part: i64, total: i64) -> i64 {
    (part * 100).checked_div(total).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_handles_zero_and_rounds_down() {
        assert_eq!(percent(0, 0), 0);
        assert_eq!(percent(1, 5), 20);
        assert_eq!(percent(199, 200), 99);
        assert_eq!(percent(3, 3), 100);
    }

    #[test]
    fn no_groups_give_zeros() {
        let report = build(&[], vec![], vec![]);
        assert_eq!((report.total, report.completion_percent), (0, 0));
        assert_eq!(report.by_status, StatusCounts::default());
        assert_eq!(report.by_priority, PriorityCounts::default());
    }
}
