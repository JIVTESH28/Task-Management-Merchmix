//! User types.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

/// What a user is allowed to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "user_role", rename_all = "snake_case")]
pub enum Role {
    Admin,
    Staff,
}

/// A user as shown to clients.
#[derive(Clone, Debug, Serialize, FromRow, ToSchema)]
pub struct User {
    pub id: Uuid,
    #[schema(example = "James Bond")]
    pub full_name: String,
    #[schema(example = "jamesbond@example.com")]
    pub email: String,
    pub role: Role,
}

/// The signed-in user as stored at the time of the request.
#[derive(Clone, Debug, FromRow)]
pub struct CurrentUser {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: Role,
}

impl CurrentUser {
    /// Limits which tasks the caller may see: their own ID for staff, None for admins.
    pub fn task_scope(&self) -> Option<Uuid> {
        (self.role == Role::Staff).then_some(self.id)
    }
}

impl From<CurrentUser> for User {
    /// Returns the caller as shown to clients.
    fn from(caller: CurrentUser) -> Self {
        Self {
            id: caller.id,
            full_name: caller.full_name,
            email: caller.email,
            role: caller.role,
        }
    }
}

/// A user with the stored password hash. Never serialised.
#[derive(FromRow)]
pub struct Credentials {
    #[sqlx(flatten)]
    pub user: User,
    pub hashed_password: String,
}

/// Values needed to create or refresh a seeded user.
pub struct SeedUser<'a> {
    pub full_name: &'a str,
    pub email: &'a str,
    pub hashed_password: String,
    pub role: Role,
}

/// Body listing users.
#[derive(Serialize, ToSchema)]
pub struct UsersResponse {
    pub users: Vec<User>,
}
