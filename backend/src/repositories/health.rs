//! Database reachability.

use sqlx::{PgExecutor, Result};

/// Runs the smallest possible query.
pub async fn ping(db: impl PgExecutor<'_>) -> Result<()> {
    sqlx::query("SELECT 1").execute(db).await?;
    Ok(())
}
