//! Limits failed logins per email and address, and per address across all emails.

use std::{net::IpAddr, time::Duration};

use redis::RedisResult;

use super::{memory_counters::MemoryCounters, redis::RedisStore};
use crate::error::{AppError, AppResult};

const MAX_FAILURES_PER_EMAIL: u64 = 10;
const MAX_FAILURES_PER_ADDRESS: u64 = 50;
const WINDOW: Duration = Duration::from_secs(300);

/// Counts login attempts in Redis, or in this process while Redis is down.
#[derive(Clone)]
pub struct LoginLimiter {
    redis: RedisStore,
    memory: MemoryCounters,
}

impl LoginLimiter {
    /// Creates a limiter that keeps its counters in the given store.
    pub fn new(redis: RedisStore) -> Self {
        Self {
            redis,
            memory: MemoryCounters::new(WINDOW),
        }
    }

    /// Counts an attempt on the email before the password check. Fails with 429 over a limit.
    ///
    /// Counting first stops parallel guesses on one email from passing its limit.
    pub async fn start_attempt(&self, email: &str, ip: IpAddr) -> AppResult<()> {
        let (failures, wait) = self.add(&self.address_key(ip), 0).await;
        if failures >= MAX_FAILURES_PER_ADDRESS {
            return Err(limited(wait));
        }
        let (attempts, wait) = self.add(&self.email_key(email, ip), 1).await;
        if attempts > MAX_FAILURES_PER_EMAIL {
            return Err(limited(wait));
        }
        Ok(())
    }

    /// Counts a failed login against the address.
    pub async fn record_failure(&self, ip: IpAddr) {
        self.add(&self.address_key(ip), 1).await;
    }

    /// Forgets the attempts on the email after a completed login.
    pub async fn clear(&self, email: &str, ip: IpAddr) {
        let key = self.email_key(email, ip);
        self.memory.remove(&key);
        let mut command = redis::cmd("DEL");
        command.arg(key);
        if let Err(error) = self.redis.run::<()>(&command).await {
            tracing::warn!(%error, "login attempts not cleared");
        }
    }

    /// Adds to a counter and returns the count and the seconds left in its window.
    async fn add(&self, key: &str, amount: u64) -> (u64, u64) {
        self.add_in_redis(key, amount)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "counting logins in memory");
                self.memory.add(key, amount)
            })
    }

    /// Adds to a counter in Redis, starting its window on first use.
    async fn add_in_redis(&self, key: &str, amount: u64) -> RedisResult<(u64, u64)> {
        let mut pipeline = redis::pipe();
        pipeline
            .atomic()
            .cmd("SET")
            .arg(key)
            .arg(0)
            .arg("NX")
            .arg("EX")
            .arg(WINDOW.as_secs())
            .ignore();
        pipeline.cmd("INCRBY").arg(key).arg(amount);
        pipeline.cmd("TTL").arg(key);
        self.redis.run_all(&pipeline).await
    }

    /// Returns the counter key for an email and address.
    fn email_key(&self, email: &str, ip: IpAddr) -> String {
        self.redis.key(format_args!("login-attempts:{ip}:{email}"))
    }

    /// Returns the counter key for an address.
    fn address_key(&self, ip: IpAddr) -> String {
        self.redis.key(format_args!("login-failures:{ip}"))
    }
}

/// Builds the 429 error.
fn limited(retry_after_seconds: u64) -> AppError {
    AppError::RateLimited {
        retry_after_seconds: retry_after_seconds.max(1),
    }
}
