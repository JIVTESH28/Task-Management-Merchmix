//! Report handlers.

use axum::{Json, extract::State};

use crate::{
    error::{AppResult, ErrorBody},
    extractors::ApiQuery,
    models::{
        reports::{ProgressQuery, ProgressReport},
        user::CurrentUser,
    },
    state::AppState,
    workflows::reports,
};

/// Returns task progress. Staff see numbers for their own tasks only.
#[utoipa::path(get, path = "/reports/progress", tag = "reports", security(("bearer" = [])),
    params(ProgressQuery), responses(
    (status = 200, body = ProgressReport),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn progress(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiQuery(query): ApiQuery<ProgressQuery>,
) -> AppResult<Json<ProgressReport>> {
    reports::progress(&state, &caller, query).await.map(Json)
}
