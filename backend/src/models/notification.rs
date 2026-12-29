//! Notification types.

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

/// One message for a user.
#[derive(Serialize, FromRow, ToSchema)]
pub struct Notification {
    pub id: Uuid,
    pub message: String,
    pub task_id: Uuid,
    pub read: bool,
    pub created_at: DateTime<Utc>,
}

/// The newest notifications and the number still unread.
#[derive(Serialize, ToSchema)]
pub struct NotificationsResponse {
    pub notifications: Vec<Notification>,
    pub unread_count: i64,
}
