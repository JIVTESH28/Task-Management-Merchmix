//! Calendar and burndown handlers.

use axum::{Json, extract::State};

use crate::{
    error::{AppResult, ErrorBody},
    extractors::ApiQuery,
    models::{
        calendar::{BurndownResponse, CalendarResponse, PeriodQuery},
        user::CurrentUser,
    },
    state::AppState,
    workflows::calendar,
};

/// Returns tasks planned or finished in a period, and its days with activity.
#[utoipa::path(get, path = "/calendar", tag = "reports", security(("bearer" = [])),
    params(PeriodQuery), responses(
    (status = 200, body = CalendarResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn view(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiQuery(query): ApiQuery<PeriodQuery>,
) -> AppResult<Json<CalendarResponse>> {
    calendar::view(&state, &caller, query).await.map(Json)
}

/// Returns the number of open tasks at the end of each day.
#[utoipa::path(get, path = "/reports/burndown", tag = "reports", security(("bearer" = [])),
    params(PeriodQuery), responses(
    (status = 200, body = BurndownResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn burndown(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiQuery(query): ApiQuery<PeriodQuery>,
) -> AppResult<Json<BurndownResponse>> {
    calendar::burndown(&state, &caller, query).await.map(Json)
}
