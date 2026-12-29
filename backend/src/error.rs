//! The single error type for the API and its JSON shape.

use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::{HeaderValue, StatusCode, header::RETRY_AFTER},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

pub type AppResult<T> = Result<T, AppError>;

/// Everything that can go wrong while serving a request.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),
    #[error("Sign in to continue.")]
    Unauthorized,
    #[error("Email or password is incorrect.")]
    InvalidCredentials,
    #[error("The code is incorrect or no longer valid.")]
    InvalidCode,
    #[error("{0}")]
    Forbidden(&'static str),
    #[error("{0}")]
    NotFound(&'static str),
    #[error("{0}")]
    Conflict(&'static str),
    #[error("The request body is too large.")]
    PayloadTooLarge,
    #[error("Too many failed sign-ins. Try again in a few minutes.")]
    RateLimited { retry_after_seconds: u64 },
    #[error("This method is not supported here.")]
    MethodNotAllowed,
    #[error("The service is busy. Try again shortly.")]
    Unavailable,
    /// Postgres undid the transaction to resolve a clash with another one.
    #[error("The service is busy. Try again shortly.")]
    TransactionAborted,
    #[error("Something went wrong.")]
    Internal(#[source] anyhow::Error),
}

/// Body of every error response.
#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

/// Machine-readable code and human-readable message.
#[derive(Serialize, ToSchema)]
pub struct ErrorDetail {
    #[schema(example = "forbidden")]
    pub code: &'static str,
    #[schema(example = "Only admins can create tasks.")]
    pub message: String,
}

impl AppError {
    pub const TASK_NOT_FOUND: Self = Self::NotFound("Task not found.");

    /// Returns what a violated constraint means to the client, if it has a meaning.
    fn from_constraint(name: &str) -> Option<Self> {
        Some(match name {
            "tasks_dates_check" => Self::Validation("due_date cannot be before start_date.".into()),
            "tasks_status_fkey" => Self::Validation("Unknown status.".into()),
            "statuses_name_idx" => Self::Conflict("A status with this name already exists."),
            "tasks_board_id_fkey" => Self::NotFound("Board not found."),
            "boards_team_id_fkey" => Self::NotFound("Team not found."),
            "boards_team_id_name_key" => {
                Self::Conflict("This team already has a board with that name.")
            }
            // The creator comes from the token, so the token belongs to a deleted user.
            "tasks_created_by_id_fkey" | "boards_created_by_id_fkey" => Self::Unauthorized,
            _ => return None,
        })
    }

    /// Returns the HTTP status and contract code for this error.
    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            Self::Validation(_) => (StatusCode::BAD_REQUEST, "validation_error"),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::InvalidCredentials => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
            Self::InvalidCode => (StatusCode::UNAUTHORIZED, "invalid_code"),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large"),
            Self::RateLimited { .. } => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            Self::MethodNotAllowed => (StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"),
            Self::Unavailable | Self::TransactionAborted => {
                (StatusCode::SERVICE_UNAVAILABLE, "unavailable")
            }
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }
}

impl IntoResponse for AppError {
    /// Logs internal details and returns only the public message.
    fn into_response(self) -> Response {
        if let Self::Internal(source) = &self {
            tracing::error!(error = ?source, "request failed");
        }
        let (status, code) = self.status_and_code();
        let error = ErrorDetail {
            code,
            message: self.to_string(),
        };
        let mut response = (status, Json(ErrorBody { error })).into_response();
        if let Self::RateLimited {
            retry_after_seconds,
        } = self
        {
            let value = HeaderValue::from(retry_after_seconds);
            response.headers_mut().insert(RETRY_AFTER, value);
        }
        response
    }
}

impl From<sqlx::Error> for AppError {
    /// Maps connection trouble to 503, known constraints to their meaning, and the rest to 500.
    fn from(error: sqlx::Error) -> Self {
        match &error {
            sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
                tracing::warn!(%error, "database unavailable");
                Self::Unavailable
            }
            sqlx::Error::Database(source) => {
                if let Some("40001" | "40P01") = source.code().as_deref() {
                    return Self::TransactionAborted;
                }
                source
                    .constraint()
                    .and_then(Self::from_constraint)
                    .unwrap_or_else(|| Self::Internal(error.into()))
            }
            _ => Self::Internal(error.into()),
        }
    }
}

impl From<JsonRejection> for AppError {
    /// Maps an oversized body to 413 and any other unreadable body to a validation error.
    fn from(rejection: JsonRejection) -> Self {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            return Self::PayloadTooLarge;
        }
        Self::Validation(rejection.body_text())
    }
}

impl From<PathRejection> for AppError {
    /// Maps a bad path parameter, such as a malformed UUID, to a validation error.
    fn from(rejection: PathRejection) -> Self {
        Self::Validation(rejection.body_text())
    }
}

impl From<QueryRejection> for AppError {
    /// Maps a bad query string to a validation error.
    fn from(rejection: QueryRejection) -> Self {
        Self::Validation(rejection.body_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_details_stay_out_of_the_message() {
        let error = AppError::Internal(anyhow::anyhow!("password=hunter2"));
        assert_eq!(error.to_string(), "Something went wrong.");
    }

    #[test]
    fn pool_timeout_is_unavailable() {
        assert!(matches!(
            AppError::from(sqlx::Error::PoolTimedOut),
            AppError::Unavailable
        ));
    }
}
