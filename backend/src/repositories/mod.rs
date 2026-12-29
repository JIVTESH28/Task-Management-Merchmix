//! SQL for each table. Functions take any executor, so services choose the transaction scope.

pub mod boards;
pub mod challenges;
pub mod columns;
pub mod email_logs;
pub mod health;
pub mod invites;
pub mod links;
pub mod notifications;
pub mod reports;
pub mod sessions;
pub mod tasks;
pub mod teams;
pub mod users;
