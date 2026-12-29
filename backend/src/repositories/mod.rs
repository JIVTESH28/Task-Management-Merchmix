//! SQL for each table. Functions take any executor, so services choose the transaction scope.

pub mod boards;
pub mod calendar;
pub mod challenges;
pub mod columns;
pub mod email_logs;
pub mod health;
pub mod history;
pub mod invites;
pub mod links;
pub mod notifications;
pub mod performance;
pub mod reports;
pub mod sessions;
pub mod statuses;
pub mod tasks;
pub mod teams;
pub mod time_entries;
pub mod users;
