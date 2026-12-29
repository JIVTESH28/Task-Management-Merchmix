//! Task management API: password login with an emailed code, role checks, and cached task lists.
//!
//! `docs/ARCHITECTURE.md` lists which module may use which.

pub mod config;
pub mod error;
pub mod extractors;
pub mod handlers;
pub mod helpers;
pub mod infra;
pub mod models;
mod openapi;
pub mod repositories;
pub mod router;
pub mod server;
pub mod state;
pub mod workflows;
