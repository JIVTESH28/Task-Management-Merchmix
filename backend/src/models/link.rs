//! Links between tasks.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use super::task::TaskRef;

/// How the source task relates to the target, as stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "task_link_kind", rename_all = "snake_case")]
pub enum LinkKind {
    Blocks,
    RelatesTo,
    Duplicates,
}

/// How the open task relates to the other one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LinkRelation {
    Blocks,
    BlockedBy,
    RelatesTo,
    Duplicates,
    DuplicatedBy,
}

impl From<LinkKind> for LinkRelation {
    /// Returns the relation as seen from the link's source.
    fn from(kind: LinkKind) -> Self {
        kind.seen_from(true)
    }
}

impl LinkKind {
    /// Returns the relation as seen from the link's source or its target.
    fn seen_from(self, source: bool) -> LinkRelation {
        match (self, source) {
            (Self::Blocks, true) => LinkRelation::Blocks,
            (Self::Blocks, false) => LinkRelation::BlockedBy,
            (Self::RelatesTo, _) => LinkRelation::RelatesTo,
            (Self::Duplicates, true) => LinkRelation::Duplicates,
            (Self::Duplicates, false) => LinkRelation::DuplicatedBy,
        }
    }
}

/// A stored link joined with the task at its other end.
#[derive(FromRow)]
pub struct LinkRow {
    link_id: Uuid,
    kind: LinkKind,
    from_source: bool,
    #[sqlx(flatten)]
    task: TaskRef,
}

/// A link as seen from the open task.
#[derive(Serialize, ToSchema)]
pub struct TaskLink {
    pub id: Uuid,
    pub relation: LinkRelation,
    pub task: TaskRef,
}

impl From<LinkRow> for TaskLink {
    /// Expresses the stored link from the open task's side.
    fn from(row: LinkRow) -> Self {
        Self {
            id: row.link_id,
            relation: row.kind.seen_from(row.from_source),
            task: row.task,
        }
    }
}

/// The other task and how the open task relates to it.
#[derive(Deserialize, ToSchema)]
pub struct CreateLinkRequest {
    pub target_id: Uuid,
    pub kind: LinkKind,
}
