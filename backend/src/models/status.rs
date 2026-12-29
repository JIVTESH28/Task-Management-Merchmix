//! Task status types.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

use super::present;

const MAX_KEY_CHARS: usize = 50;

/// What a status means for progress. A task in a `done` status is finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "status_category", rename_all = "snake_case")]
pub enum StatusCategory {
    Todo,
    Active,
    Done,
}

/// A well-formed status key. The database decides whether the status exists.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, sqlx::Type, ToSchema,
)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
#[schema(value_type = String, example = "in_progress")]
pub struct StatusKey(String);

impl StatusKey {
    /// Returns the key for new tasks.
    pub fn todo() -> Self {
        Self("todo".into())
    }

    /// Makes a key from a status name that differs from every key in `taken`.
    pub fn from_name(name: &str, taken: &[Self]) -> Self {
        let words: Vec<String> = name
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_ascii_lowercase)
            .collect();
        let base = if words.is_empty() {
            "status".to_owned()
        } else {
            words.join("_")
        };
        let mut key = Self(base.clone());
        let mut number = 1;
        while taken.contains(&key) {
            number += 1;
            key = Self(format!("{base}_{number}"));
        }
        key
    }
}

impl TryFrom<String> for StatusKey {
    type Error = &'static str;

    /// Accepts lowercase letters, digits and underscores.
    fn try_from(key: String) -> Result<Self, Self::Error> {
        let well_formed = (1..=MAX_KEY_CHARS).contains(&key.len())
            && key
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_'));
        if well_formed {
            Ok(Self(key))
        } else {
            Err("Unknown status.")
        }
    }
}

/// A task status, which is a column on every board.
#[derive(Clone, Debug, Serialize, FromRow, ToSchema)]
pub struct Status {
    pub key: StatusKey,
    #[schema(example = "In progress")]
    pub name: String,
    pub category: StatusCategory,
    pub position: i32,
    pub built_in: bool,
}

/// Every status in board order.
#[derive(Serialize, ToSchema)]
pub struct StatusesResponse {
    pub statuses: Vec<Status>,
}

/// Fields for a new status.
#[derive(Deserialize, ToSchema)]
pub struct CreateStatusRequest {
    #[schema(example = "In test", max_length = 40)]
    pub name: String,
    pub category: StatusCategory,
}

/// Fields to change. `before_key` names the status that follows, and null means the end.
#[derive(Deserialize, ToSchema)]
pub struct UpdateStatusRequest {
    #[schema(max_length = 40)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub before_key: Option<Option<StatusKey>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_come_from_names_and_differ() {
        let todo = StatusKey::todo();
        assert_eq!(StatusKey::from_name(" In-Test  2 ", &[]).0, "in_test_2");
        assert_eq!(StatusKey::from_name("Todo!", &[todo]).0, "todo_2");
        assert_eq!(StatusKey::from_name("\u{691c}\u{8a3c}", &[]).0, "status");
    }

    #[test]
    fn malformed_keys_are_refused() {
        for key in ["", "In test", "a\0b", &"a".repeat(51)] {
            assert!(StatusKey::try_from(key.to_owned()).is_err());
        }
        assert!(StatusKey::try_from("in_test_2".to_owned()).is_ok());
    }
}
