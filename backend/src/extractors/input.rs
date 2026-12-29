//! JSON, path and query extractors with contract-shaped rejections.

use axum::extract::{FromRequest, FromRequestParts, Json, Path, Query, Request};
use serde::de::DeserializeOwned;
use tokio::time::timeout;

use crate::{error::AppError, state::AppState};

/// JSON body that arrives within the read timeout.
pub struct ApiJson<T>(pub T);

impl<T: DeserializeOwned> FromRequest<AppState> for ApiJson<T> {
    type Rejection = AppError;

    /// Reads and parses the body. A slow, oversized or invalid body fails.
    async fn from_request(request: Request, state: &AppState) -> Result<Self, Self::Rejection> {
        let body = Json::<T>::from_request(request, state);
        let Json(value) = timeout(state.config.request_read_timeout, body)
            .await
            .map_err(|_| AppError::Validation("The request body took too long.".into()))??;
        Ok(Self(value))
    }
}

/// Path parameter.
#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(AppError))]
pub struct ApiPath<T>(pub T);

/// Query string.
#[derive(FromRequestParts)]
#[from_request(via(Query), rejection(AppError))]
pub struct ApiQuery<T>(pub T);
