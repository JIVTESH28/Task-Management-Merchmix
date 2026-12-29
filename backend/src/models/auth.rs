//! Login, verification and development email types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::user::User;

/// Email and password.
#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    #[schema(example = "admin@example.com")]
    pub email: String,
    #[schema(example = "Admin@12345")]
    pub password: String,
}

/// Points to the challenge that the emailed code answers.
#[derive(Serialize, ToSchema)]
pub struct LoginResponse {
    pub login_challenge_id: Uuid,
    pub expires_in_seconds: u64,
    pub message: &'static str,
}

/// Challenge ID and the six-digit code.
#[derive(Deserialize, ToSchema)]
pub struct VerifyRequest {
    pub login_challenge_id: Uuid,
    #[schema(example = "123456")]
    pub code: String,
}

/// Access token and its owner.
#[derive(Serialize, ToSchema)]
pub struct TokenResponse {
    pub access_token: String,
    #[schema(example = "Bearer")]
    pub token_type: &'static str,
    pub expires_in_seconds: u64,
    pub user: User,
}

/// New tokens for a session. Only the body is sent as JSON.
pub struct SignedIn {
    pub body: TokenResponse,
    pub refresh_token: String,
    pub refresh_expires_in_seconds: u64,
}

/// A login challenge with its email log, ready to store.
pub struct NewChallenge<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub code_hash: &'a [u8],
    pub ttl_seconds: f64,
    pub to_email: &'a str,
    pub subject: &'a str,
}

/// A sent email as stored. The code is not part of the row.
#[derive(FromRow)]
pub struct EmailLog {
    pub login_challenge_id: Uuid,
    pub to_email: String,
    pub subject: String,
    pub created_at: DateTime<Utc>,
}

/// Optional recipient filter.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct EmailLogQuery {
    /// Only look at mail sent to this address.
    pub email: Option<String>,
}

/// Latest email with its readable code. Development only.
#[derive(Serialize, ToSchema)]
pub struct EmailLogResponse {
    pub to: String,
    pub subject: String,
    #[schema(example = "123456")]
    pub code: String,
    pub login_challenge_id: Uuid,
    pub created_at: DateTime<Utc>,
}
