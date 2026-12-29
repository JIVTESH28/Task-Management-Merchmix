//! Invite types. Requests carrying a token have no `Debug`, so they cannot be logged by accident.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use super::user::Role;

/// Who to invite, with which role, into which teams.
#[derive(Deserialize, ToSchema)]
pub struct CreateInviteRequest {
    #[schema(example = "q@example.com")]
    pub email: String,
    #[schema(example = "Q Branch", max_length = 200)]
    pub full_name: String,
    pub role: Role,
    #[schema(max_items = 100)]
    pub team_ids: Vec<Uuid>,
}

/// A new invite with its token, which is never shown again.
#[derive(Serialize, ToSchema)]
pub struct CreatedInvite {
    pub id: Uuid,
    pub email: String,
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

/// A pending invite.
#[derive(Serialize, FromRow, ToSchema)]
pub struct Invite {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub role: Role,
    pub expires_at: DateTime<Utc>,
}

/// Body listing pending invites.
#[derive(Serialize, ToSchema)]
pub struct InvitesResponse {
    pub invites: Vec<Invite>,
}

/// The token from an invite link.
#[derive(Deserialize, ToSchema)]
pub struct PreviewInviteRequest {
    pub token: String,
}

/// Who the invite is for.
#[derive(Serialize, FromRow, ToSchema)]
pub struct InvitePreview {
    pub email: String,
    pub full_name: String,
}

/// The token from an invite link and the password for the new account.
#[derive(Deserialize, ToSchema)]
pub struct AcceptInviteRequest {
    pub token: String,
    #[schema(min_length = 10, max_length = 128)]
    pub password: String,
}
