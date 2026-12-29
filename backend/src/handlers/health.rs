//! Health check.

use axum::{Json, extract::State};

use crate::{
    error::{AppResult, ErrorBody},
    models::health::HealthResponse,
    state::AppState,
    workflows,
};

/// Reports whether the API can serve requests. Fails with 503 when Postgres is unreachable.
#[utoipa::path(get, path = "/health", tag = "health", responses(
    (status = 200, body = HealthResponse),
    (status = 503, body = ErrorBody)
))]
pub async fn health(State(state): State<AppState>) -> AppResult<Json<HealthResponse>> {
    workflows::health::check(&state).await.map(Json)
}
