//! Health types.

use serde::Serialize;
use utoipa::ToSchema;

/// State of the service and what it depends on.
#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    /// `ok`, or `degraded` when Redis is down.
    #[schema(example = "ok")]
    pub status: &'static str,
    #[schema(example = "up")]
    pub database: &'static str,
    /// `up` or `down`. The API works without Redis, only slower.
    #[schema(example = "up")]
    pub redis: &'static str,
}
