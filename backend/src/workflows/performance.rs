//! Performance of teams and people, and their finished tasks.

use super::period::{check_days, check_places};
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::{
        performance::{
            AccomplishmentsQuery, AccomplishmentsResponse, PerformanceQuery, PerformanceResponse,
        },
        user::CurrentUser,
    },
    repositories::{
        performance::{self, AccomplishmentPage, PerformanceScope},
        reports,
    },
    state::AppState,
};

const DEFAULT_PAGE_SIZE: i64 = 50;
const MAX_PAGE_SIZE: i64 = 100;

/// Returns numbers for each team and person. Staff get only their own.
pub async fn view(
    state: &AppState,
    caller: &CurrentUser,
    query: PerformanceQuery,
) -> AppResult<PerformanceResponse> {
    check_days(query.from, query.to)?;
    let scope = PerformanceScope {
        user_id: caller.task_scope(),
        from: query.from,
        to: query.to,
        team_id: query.team_id,
    };
    let mut transaction = reports::begin_snapshot(&state.db).await?;
    check_places(&mut transaction, scope.user_id, scope.team_id, None).await?;
    let teams = performance::teams(&mut *transaction, &scope).await?;
    let people = performance::people(&mut *transaction, &scope).await?;
    transaction.commit().await?;
    Ok(PerformanceResponse { teams, people })
}

/// Returns one page of tasks finished in the period. Staff get only their own.
pub async fn accomplishments(
    state: &AppState,
    caller: &CurrentUser,
    query: AccomplishmentsQuery,
) -> AppResult<AccomplishmentsResponse> {
    check_days(query.from, query.to)?;
    let page = clean_page(&query)?;
    let scope = PerformanceScope {
        user_id: caller.task_scope(),
        from: query.from,
        to: query.to,
        team_id: query.team_id,
    };
    let mut transaction = reports::begin_snapshot(&state.db).await?;
    check_places(&mut transaction, scope.user_id, scope.team_id, None).await?;
    let items = performance::accomplishments(&mut *transaction, &scope, &page).await?;
    let total = performance::count_accomplishments(&mut *transaction, &scope, &page).await?;
    transaction.commit().await?;
    Ok(AccomplishmentsResponse { items, total })
}

/// Checks the email and the page limits.
fn clean_page(query: &AccomplishmentsQuery) -> AppResult<AccomplishmentPage> {
    let page = AccomplishmentPage {
        email: query
            .assignee_email
            .as_deref()
            .map(validation::email)
            .transpose()?,
        limit: query.limit.unwrap_or(DEFAULT_PAGE_SIZE),
        offset: query.offset.unwrap_or(0),
    };
    if !(1..=MAX_PAGE_SIZE).contains(&page.limit) || page.offset < 0 {
        return Err(AppError::Validation(format!(
            "limit must be between 1 and {MAX_PAGE_SIZE}, and offset must not be negative."
        )));
    }
    Ok(page)
}
