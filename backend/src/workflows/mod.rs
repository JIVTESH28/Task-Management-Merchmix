//! Business processes. A workflow combines repositories, helpers and infra.

pub mod assign_tasks;
pub mod boards;
pub mod calendar;
pub mod cleanup;
pub mod create_task;
pub mod delete_task;
pub mod email_log;
pub mod health;
mod hierarchy;
pub mod history;
pub mod invites;
pub mod link_tasks;
pub mod list_tasks;
pub mod login;
mod membership;
pub mod move_task;
pub mod my_tasks;
pub mod notifications;
pub mod performance;
mod period;
pub mod reports;
pub mod seed;
pub mod sessions;
pub mod statuses;
pub mod task_detail;
pub mod teams;
pub mod time_entries;
pub mod update_task;
pub mod users;
pub mod verify_code;

use std::time::Duration;

use tracing::Instrument;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

const TRANSACTION_RETRIES: u32 = 2;

/// Runs the work in its own task, so it finishes even if the client disconnects.
async fn run_to_completion<T: Send + 'static>(
    state: &AppState,
    work: impl Future<Output = AppResult<T>> + Send + 'static,
) -> AppResult<T> {
    state
        .running
        .spawn(work.in_current_span())
        .await
        .map_err(|error| AppError::Internal(error.into()))?
}

/// Runs a whole transaction, and runs it again when Postgres undid it because of a clash.
async fn retry_aborted<T, F>(transaction: impl Fn() -> F) -> AppResult<T>
where
    F: Future<Output = AppResult<T>>,
{
    for attempt in 1..=TRANSACTION_RETRIES {
        match transaction().await {
            Err(AppError::TransactionAborted) => {
                tracing::warn!(attempt, "transaction aborted, retrying");
                let jitter = rand::random_range(0.5..1.5);
                let wait = Duration::from_millis(20) * 2_u32.pow(attempt - 1);
                tokio::time::sleep(wait.mul_f64(jitter)).await;
            }
            result => return result,
        }
    }
    transaction().await
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// Runs work that always fails with the given error and returns how often it ran.
    async fn count_runs(error: fn() -> AppError) -> u32 {
        let runs = Cell::new(0);
        let result: AppResult<()> = retry_aborted(|| async {
            runs.set(runs.get() + 1);
            Err(error())
        })
        .await;
        assert!(result.is_err());
        runs.get()
    }

    #[tokio::test]
    async fn only_aborted_transactions_run_again() {
        assert_eq!(count_runs(|| AppError::TransactionAborted).await, 3);
        assert_eq!(count_runs(|| AppError::Unavailable).await, 1);
        assert_eq!(count_runs(|| AppError::TASK_NOT_FOUND).await, 1);
    }
}
