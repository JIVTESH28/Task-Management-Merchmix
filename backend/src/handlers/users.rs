//! User routes.

use axum::{Json, extract::State};

use crate::{
    error::{AppResult, ErrorBody},
    extractors::AdminUser,
    models::user::UsersResponse,
    state::AppState,
    workflows::users,
};

/// Lists all users. Admin only.
#[utoipa::path(get, path = "/users", tag = "users", security(("bearer" = [])), responses(
    (status = 200, body = UsersResponse),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<UsersResponse>> {
    users::list(&state).await.map(Json)
}
