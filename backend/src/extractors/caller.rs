//! Identifies the caller from the bearer token.

use axum::{
    extract::FromRequestParts,
    http::{Method, header::AUTHORIZATION, request::Parts},
};

use crate::{
    error::AppError,
    models::user::{CurrentUser, Role},
    state::AppState,
    workflows::sessions,
};

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    /// Checks the `Authorization: Bearer` token and its session, or fails with 401.
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let (scheme, token) = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split_once(' '))
            .ok_or(AppError::Unauthorized)?;
        if !scheme.eq_ignore_ascii_case("bearer") {
            return Err(AppError::Unauthorized);
        }
        sessions::authenticate(state, token.trim()).await
    }
}

/// A signed-in admin. Place it before the body so staff get 403 whatever they send.
pub struct AdminUser(pub CurrentUser);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    /// Accepts admins, and fails with 401 or 403 for everyone else.
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let caller = CurrentUser::from_request_parts(parts, state).await?;
        match caller.role {
            Role::Admin => Ok(Self(caller)),
            Role::Staff => Err(AppError::Forbidden(admin_only_message(parts))),
        }
    }
}

/// Returns the refusal message for the requested action.
fn admin_only_message(parts: &Parts) -> &'static str {
    match (&parts.method, parts.uri.path()) {
        (&Method::POST, "/tasks") => "Only admins can create tasks.",
        (&Method::POST, "/tasks/assign") => "Only admins can assign tasks.",
        _ => "Only admins can do this.",
    }
}
