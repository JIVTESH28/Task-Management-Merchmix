//! Task statuses: listing, adding, changing and removing them.
//!
//! Every change holds the status lock, so the limit and the order hold under parallel requests.

use sqlx::PgConnection;

use super::retry_aborted;
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::status::{
        CreateStatusRequest, Status, StatusKey, StatusesResponse, UpdateStatusRequest,
    },
    repositories::statuses,
    state::AppState,
};

const MAX_STATUSES: usize = 12;
const STATUS_NOT_FOUND: AppError = AppError::NotFound("Status not found.");

/// Returns every status in board order.
pub async fn list(state: &AppState) -> AppResult<StatusesResponse> {
    let statuses = statuses::list(&state.db).await?;
    Ok(StatusesResponse { statuses })
}

/// Adds a status after the last one of its category.
pub async fn create(state: &AppState, request: CreateStatusRequest) -> AppResult<Status> {
    let name = validation::required_text("Name", &request.name, validation::MAX_STATUS_NAME_CHARS)?;
    retry_aborted(|| async {
        let mut transaction = state.db.begin().await?;
        let existing = lock_and_list(&mut transaction).await?;
        if existing.len() >= MAX_STATUSES {
            return Err(AppError::Conflict("There can be at most 12 statuses."));
        }
        let index = existing
            .iter()
            .rposition(|status| status.category == request.category)
            .map_or(existing.len(), |last| last + 1);
        let mut keys: Vec<StatusKey> = existing.into_iter().map(|status| status.key).collect();
        let key = StatusKey::from_name(&name, &keys);
        statuses::create(&mut *transaction, &key, &name, request.category).await?;
        keys.insert(index, key.clone());
        statuses::reorder(&mut *transaction, &keys).await?;
        let created = find(&mut transaction, &key).await?;
        transaction.commit().await?;
        Ok(created)
    })
    .await
}

/// Renames a status, moves it, or both. Its key stays the same.
pub async fn update(
    state: &AppState,
    key: StatusKey,
    request: UpdateStatusRequest,
) -> AppResult<Status> {
    let name = request
        .name
        .as_deref()
        .map(|name| validation::required_text("Name", name, validation::MAX_STATUS_NAME_CHARS))
        .transpose()?;
    if name.is_none() && request.before_key.is_none() {
        return Err(AppError::Validation("Provide a field to change.".into()));
    }
    retry_aborted(|| async {
        let mut transaction = state.db.begin().await?;
        let existing = lock_and_list(&mut transaction).await?;
        let keys: Vec<StatusKey> = existing.into_iter().map(|status| status.key).collect();
        if !keys.contains(&key) {
            return Err(STATUS_NOT_FOUND);
        }
        if let Some(name) = &name {
            statuses::rename(&mut *transaction, &key, name).await?;
        }
        if let Some(before) = &request.before_key {
            let keys = place_before(keys, &key, before.as_ref())?;
            statuses::reorder(&mut *transaction, &keys).await?;
        }
        let updated = find(&mut transaction, &key).await?;
        transaction.commit().await?;
        Ok(updated)
    })
    .await
}

/// Deletes an added status that no task uses.
pub async fn delete(state: &AppState, key: StatusKey) -> AppResult<()> {
    retry_aborted(|| async {
        let mut transaction = state.db.begin().await?;
        statuses::lock_all(&mut *transaction).await?;
        if find(&mut transaction, &key).await?.built_in {
            return Err(AppError::Conflict("Built-in statuses cannot be deleted."));
        }
        if !statuses::delete(&mut *transaction, &key).await? {
            return Err(AppError::Conflict("Tasks still use this status."));
        }
        transaction.commit().await?;
        Ok(())
    })
    .await
}

/// Holds the status lock and returns every status in board order.
async fn lock_and_list(connection: &mut PgConnection) -> AppResult<Vec<Status>> {
    statuses::lock_all(&mut *connection).await?;
    Ok(statuses::list(&mut *connection).await?)
}

/// Returns one status, or fails with 404.
async fn find(connection: &mut PgConnection, key: &StatusKey) -> AppResult<Status> {
    statuses::list(connection)
        .await?
        .into_iter()
        .find(|status| status.key == *key)
        .ok_or(STATUS_NOT_FOUND)
}

/// Returns the keys with `key` moved directly before another one, or to the end.
fn place_before(
    mut keys: Vec<StatusKey>,
    key: &StatusKey,
    before: Option<&StatusKey>,
) -> AppResult<Vec<StatusKey>> {
    if before == Some(key) {
        return Ok(keys);
    }
    keys.retain(|other| other != key);
    let index = match before {
        None => keys.len(),
        Some(before) => keys
            .iter()
            .position(|other| other == before)
            .ok_or_else(|| AppError::Validation("before_key is not a known status.".into()))?,
    };
    keys.insert(index, key.clone());
    Ok(keys)
}
