//! User lookups.

use crate::{error::AppResult, models::user::UsersResponse, repositories::users, state::AppState};

/// Returns every user.
pub async fn list(state: &AppState) -> AppResult<UsersResponse> {
    let users = users::list(&state.db).await?;
    Ok(UsersResponse { users })
}
