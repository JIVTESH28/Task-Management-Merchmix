//! Performance and accomplishment handlers.

use axum::{Json, extract::State};

use crate::{
    error::{AppResult, ErrorBody},
    extractors::ApiQuery,
    models::{
        performance::{
            AccomplishmentsQuery, AccomplishmentsResponse, PerformanceQuery, PerformanceResponse,
        },
        user::CurrentUser,
    },
    state::AppState,
    workflows::performance,
};

/// Returns numbers for each team and person. Staff see only their own.
#[utoipa::path(get, path = "/reports/performance", tag = "reports", security(("bearer" = [])),
    params(PerformanceQuery), responses(
    (status = 200, body = PerformanceResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn view(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiQuery(query): ApiQuery<PerformanceQuery>,
) -> AppResult<Json<PerformanceResponse>> {
    performance::view(&state, &caller, query).await.map(Json)
}

/// Lists tasks finished in a period, newest first. Staff see only their own.
#[utoipa::path(get, path = "/reports/accomplishments", tag = "reports", security(("bearer" = [])),
    params(AccomplishmentsQuery), responses(
    (status = 200, body = AccomplishmentsResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn accomplishments(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiQuery(query): ApiQuery<AccomplishmentsQuery>,
) -> AppResult<Json<AccomplishmentsResponse>> {
    performance::accomplishments(&state, &caller, query)
        .await
        .map(Json)
}
