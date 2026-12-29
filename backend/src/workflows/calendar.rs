//! Calendar and burndown.

use sqlx::{Postgres, Transaction};

use super::period::{check_days, check_places};
use crate::{
    error::AppResult,
    helpers::validation,
    models::{
        calendar::{BurndownResponse, CalendarResponse, PeriodQuery},
        user::CurrentUser,
    },
    repositories::{
        calendar::{self, PeriodScope},
        reports,
    },
    state::AppState,
};

const MAX_TASKS: usize = 1_000;

/// Returns the period's tasks and its days with activity. Staff get only their own.
pub async fn view(
    state: &AppState,
    caller: &CurrentUser,
    query: PeriodQuery,
) -> AppResult<CalendarResponse> {
    let (mut transaction, scope) = open(state, caller, query).await?;
    // One extra row tells whether the list was cut short.
    let mut tasks = calendar::tasks(&mut *transaction, &scope, MAX_TASKS as i64 + 1).await?;
    let days = calendar::days(&mut *transaction, &scope).await?;
    transaction.commit().await?;
    let truncated = tasks.len() > MAX_TASKS;
    tasks.truncate(MAX_TASKS);
    Ok(CalendarResponse {
        tasks,
        days,
        truncated,
    })
}

/// Returns the open tasks at the end of each day. Staff get only their own.
pub async fn burndown(
    state: &AppState,
    caller: &CurrentUser,
    query: PeriodQuery,
) -> AppResult<BurndownResponse> {
    let (mut transaction, scope) = open(state, caller, query).await?;
    let days = calendar::burndown(&mut *transaction, &scope).await?;
    transaction.commit().await?;
    Ok(BurndownResponse { days })
}

/// Checks the filters and returns them with the snapshot to read from.
async fn open(
    state: &AppState,
    caller: &CurrentUser,
    query: PeriodQuery,
) -> AppResult<(Transaction<'static, Postgres>, PeriodScope)> {
    check_days(query.from, query.to)?;
    let scope = PeriodScope {
        user_id: caller.task_scope(),
        from: query.from,
        to: query.to,
        team_id: query.team_id,
        board_id: query.board_id,
        email: query
            .assignee_email
            .as_deref()
            .map(validation::email)
            .transpose()?,
    };
    let mut transaction = reports::begin_snapshot(&state.db).await?;
    check_places(
        &mut transaction,
        scope.user_id,
        scope.team_id,
        scope.board_id,
    )
    .await?;
    Ok((transaction, scope))
}
