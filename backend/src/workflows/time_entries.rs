//! Timers and logged time.

use chrono::{Days, Utc};
use uuid::Uuid;

use super::retry_aborted;
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::{
        time_entry::{
            LogTimeRequest, StopTimerRequest, TaskTimeResponse, TimeEntry, TimerResponse,
        },
        user::CurrentUser,
    },
    repositories::{
        tasks,
        time_entries::{self, NewEntry},
        users,
    },
    state::AppState,
};

const MAX_NOTE_CHARS: usize = 500;
const MAX_ENTRY_MINUTES: i32 = 1440;
const MAX_ENTRIES: i64 = 200;
const NO_TIMER: AppError = AppError::NotFound("No timer is running.");

/// Returns the caller's running timer, if any.
pub async fn current(state: &AppState, caller: &CurrentUser) -> AppResult<TimerResponse> {
    let entry = time_entries::running(&state.db, caller.id).await?;
    Ok(TimerResponse { entry })
}

/// Starts a timer on the task and saves the caller's other one. A timer already on the task goes on.
pub async fn start(state: &AppState, caller: &CurrentUser, task_id: Uuid) -> AppResult<TimeEntry> {
    retry_aborted(|| start_in_transaction(state, caller, task_id)).await
}

/// Switches the caller's timer to the task in one transaction.
async fn start_in_transaction(
    state: &AppState,
    caller: &CurrentUser,
    task_id: Uuid,
) -> AppResult<TimeEntry> {
    let mut transaction = state.db.begin().await?;
    // The lock on the user makes parallel starts by one person run one after another.
    users::lock(&mut *transaction, caller.id)
        .await?
        .ok_or(AppError::Unauthorized)?;
    if !time_entries::lock_task(&mut *transaction, caller.task_scope(), task_id).await? {
        return Err(AppError::TASK_NOT_FOUND);
    }
    time_entries::stop_others(&mut *transaction, caller.id, task_id).await?;
    time_entries::start(&mut *transaction, caller.id, task_id).await?;
    let entry = time_entries::running(&mut *transaction, caller.id)
        .await?
        .ok_or(NO_TIMER)?;
    transaction.commit().await?;
    Ok(entry)
}

/// Stops the caller's timer and saves it.
pub async fn stop(
    state: &AppState,
    caller: &CurrentUser,
    request: StopTimerRequest,
) -> AppResult<TimeEntry> {
    let note = request
        .note
        .as_deref()
        .map(|note| validation::optional_text("Note", note, MAX_NOTE_CHARS))
        .transpose()?;
    time_entries::stop(&state.db, caller.id, note.as_deref())
        .await?
        .ok_or(NO_TIMER)
}

/// Returns time logged on the task. Staff get only their own.
pub async fn of_task(
    state: &AppState,
    caller: &CurrentUser,
    task_id: Uuid,
) -> AppResult<TaskTimeResponse> {
    let scope = caller.task_scope();
    let mut connection = state.db.acquire().await?;
    tasks::place(&mut *connection, scope, task_id)
        .await?
        .ok_or(AppError::TASK_NOT_FOUND)?;
    Ok(TaskTimeResponse {
        entries: time_entries::of_task(&mut *connection, task_id, scope, MAX_ENTRIES).await?,
        total_minutes: time_entries::total_minutes(&mut *connection, task_id, scope).await?,
    })
}

/// Logs time on the task by hand for the caller.
pub async fn log(
    state: &AppState,
    caller: &CurrentUser,
    task_id: Uuid,
    request: LogTimeRequest,
) -> AppResult<TimeEntry> {
    let entry = clean_entry(caller, task_id, request)?;
    let mut transaction = state.db.begin().await?;
    if !time_entries::lock_task(&mut *transaction, caller.task_scope(), task_id).await? {
        return Err(AppError::TASK_NOT_FOUND);
    }
    let created = time_entries::create(&mut *transaction, &entry).await?;
    transaction.commit().await?;
    Ok(created)
}

/// Checks the date, minutes and note of time logged by hand.
fn clean_entry(
    caller: &CurrentUser,
    task_id: Uuid,
    request: LogTimeRequest,
) -> AppResult<NewEntry> {
    validation::date(Some(request.work_date))?;
    // Time zones ahead of UTC are already on the next day.
    if request.work_date > Utc::now().date_naive() + Days::new(1) {
        return Err(AppError::Validation(
            "work_date cannot be in the future.".into(),
        ));
    }
    if !(1..=MAX_ENTRY_MINUTES).contains(&request.minutes) {
        return Err(AppError::Validation(format!(
            "minutes must be between 1 and {MAX_ENTRY_MINUTES}."
        )));
    }
    let note = request.note.as_deref().unwrap_or_default();
    Ok(NewEntry {
        task_id,
        user_id: caller.id,
        work_date: request.work_date,
        minutes: request.minutes,
        note: validation::optional_text("Note", note, MAX_NOTE_CHARS)?,
    })
}

/// Deletes an entry. Staff can delete only their own.
pub async fn delete(state: &AppState, caller: &CurrentUser, id: Uuid) -> AppResult<()> {
    if time_entries::delete(&state.db, id, caller.task_scope()).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("Time entry not found."))
    }
}
