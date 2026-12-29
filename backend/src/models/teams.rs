//! Team types.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use super::user::User;

/// A team and its size.
#[derive(Serialize, FromRow, ToSchema)]
pub struct Team {
    pub id: Uuid,
    #[schema(example = "Design")]
    pub name: String,
    pub member_count: i64,
}

/// Body listing teams.
#[derive(Serialize, ToSchema)]
pub struct TeamsResponse {
    pub teams: Vec<Team>,
}

/// Name of a new team.
#[derive(Deserialize, ToSchema)]
pub struct CreateTeamRequest {
    #[schema(example = "Design", max_length = 100)]
    pub name: String,
}

/// Users to add to a team.
#[derive(Deserialize, ToSchema)]
pub struct AddMembersRequest {
    #[schema(min_items = 1, max_items = 100)]
    pub user_ids: Vec<Uuid>,
}

/// Body listing the members of one team.
#[derive(Serialize, ToSchema)]
pub struct MembersResponse {
    pub members: Vec<User>,
}
