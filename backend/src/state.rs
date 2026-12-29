//! Shared application state handed to every request.

use std::sync::Arc;

use anyhow::Result;
use sqlx::PgPool;
use tokio_util::task::TaskTracker;

use crate::{
    config::Config,
    helpers::{password::PasswordService, token::TokenService},
    infra::{
        login_limiter::LoginLimiter, mailbox::Mailbox, redis::RedisStore, task_cache::TaskCache,
    },
};

/// Cheap-to-clone handles to the pool, Redis and stateless services.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: PgPool,
    pub redis: RedisStore,
    pub passwords: PasswordService,
    pub tokens: TokenService,
    pub task_cache: TaskCache,
    pub login_limiter: LoginLimiter,
    pub mailbox: Mailbox,
    /// Work that must finish before the server stops.
    pub running: TaskTracker,
}

impl AppState {
    /// Wires the services together from a config and an open pool.
    pub fn new(config: Config, db: PgPool) -> Result<Self> {
        let redis = RedisStore::new(&config.redis_url, &config.redis_key_prefix)?;
        Ok(Self {
            db,
            passwords: PasswordService::new()?,
            tokens: TokenService::new(&config.jwt_secret)?,
            task_cache: TaskCache::new(redis.clone(), config.cache_ttl),
            login_limiter: LoginLimiter::new(redis.clone()),
            running: TaskTracker::new(),
            mailbox: Mailbox::new(redis.clone(), config.otp_ttl, config.is_development()),
            redis,
            config: Arc::new(config),
        })
    }
}
