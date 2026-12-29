//! Integration tests against real Postgres and Redis.
//!
//! Each test gets its own database from `sqlx::test` and its own Redis key prefix.

mod auth;
mod invites;
mod planning;
mod platform;
mod reports;
mod sessions;
mod support;
mod tasks;
mod teams;
