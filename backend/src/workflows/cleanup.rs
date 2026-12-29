//! Regular removal of expired sign-in data.

use std::time::Duration;

use tokio::time::{MissedTickBehavior, interval};
use tokio_util::sync::CancellationToken;

use crate::{
    error::AppResult,
    repositories::{challenges, sessions},
    state::AppState,
};

const INTERVAL: Duration = Duration::from_secs(600);
const BATCH_SIZE: i64 = 1_000;
const MAX_BATCHES: usize = 20;

/// Removes expired data now and then every ten minutes, until told to stop.
pub async fn run(state: AppState, stop: CancellationToken) {
    let mut timer = interval(INTERVAL);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let work = async {
        loop {
            timer.tick().await;
            if let Err(error) = remove_expired(&state).await {
                tracing::warn!(%error, "cleanup failed, it runs again later");
            }
        }
    };
    stop.run_until_cancelled(work).await;
}

/// Removes expired rows in small batches, up to a fixed number of batches.
pub async fn remove_expired(state: &AppState) -> AppResult<()> {
    for _ in 0..MAX_BATCHES {
        let removed = challenges::delete_expired(&state.db, BATCH_SIZE).await?
            + challenges::delete_old_wrong_codes(&state.db, BATCH_SIZE).await?
            + sessions::delete_expired(&state.db, BATCH_SIZE).await?;
        if removed == 0 {
            break;
        }
    }
    Ok(())
}
