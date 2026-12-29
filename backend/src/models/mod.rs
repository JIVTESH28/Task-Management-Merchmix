//! Database rows and the request and response bodies built from them.

pub mod auth;
pub mod board;
pub mod calendar;
pub mod health;
pub mod history;
pub mod invites;
pub mod link;
pub mod notification;
pub mod performance;
pub mod reports;
pub mod status;
pub mod task;
pub mod teams;
pub mod time_entry;
pub mod user;

use serde::{Deserialize, Deserializer};

/// Wraps a field that is in the body, so an explicit null differs from a missing field.
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer).map(Some)
}
