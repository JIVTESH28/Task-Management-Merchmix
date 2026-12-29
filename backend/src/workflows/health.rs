//! Health check of the service and its dependencies.

use crate::{
    error::AppResult, models::health::HealthResponse, repositories::health, state::AppState,
};

/// Checks Postgres and Redis. Fails when Postgres is unreachable.
pub async fn check(state: &AppState) -> AppResult<HealthResponse> {
    let (database, redis_up) = tokio::join!(health::ping(&state.db), state.redis.is_up());
    database?;
    let (status, redis) = if redis_up {
        ("ok", "up")
    } else {
        ("degraded", "down")
    };
    Ok(HealthResponse {
        status,
        database: "up",
        redis,
    })
}
