//! Per-user cache of assigned tasks in Redis.
//!
//! Each user has a random version token, and cached lists are stored under a key that includes it.
//! Invalidation replaces the token, so a slow reader can only write to a key nobody reads again.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use redis::RedisResult;
use uuid::Uuid;

use crate::{infra::redis::RedisStore, models::task::AssignedTask};

/// Reads, writes and invalidates cached task lists. Redis failures count as misses.
#[derive(Clone)]
pub struct TaskCache {
    redis: RedisStore,
    ttl: Duration,
    /// Users whose list still has to be cleared, each with the ID of the latest request to do so.
    uncleared: Arc<Mutex<HashMap<Uuid, Uuid>>>,
}

/// The place in Redis for one user's list at one version.
pub struct CacheSlot(String);

impl TaskCache {
    /// Creates a cache whose lists live for `ttl`.
    pub fn new(redis: RedisStore, ttl: Duration) -> Self {
        Self {
            redis,
            ttl,
            uncleared: Arc::default(),
        }
    }

    /// Returns the user's current slot, or None when Redis is unavailable.
    ///
    /// A list that could not be cleared earlier is cleared first.
    ///
    /// Open the slot before querying the database, so a later change makes it obsolete.
    pub async fn open(&self, user_id: Uuid) -> Option<CacheSlot> {
        let uncleared = self.uncleared().get(&user_id).copied();
        if let Some(request_id) = uncleared {
            log_failure(self.clear(&[user_id], request_id).await)?;
        }
        let fresh = Uuid::new_v4().to_string();
        let mut command = redis::cmd("SET");
        // NX with GET returns the existing token, or nothing after storing the fresh one.
        command
            .arg(self.version_key(user_id))
            .arg(&fresh)
            .arg("NX")
            .arg("GET")
            .arg("EX")
            .arg(self.version_ttl_seconds());
        let existing = log_failure(self.redis.run::<Option<String>>(&command).await)?;
        let version = existing.unwrap_or(fresh);
        Some(CacheSlot(
            self.redis.key(format_args!("my-tasks:{user_id}:{version}")),
        ))
    }

    /// Returns the cached list, or None on a miss.
    pub async fn read(&self, slot: &CacheSlot) -> Option<Vec<AssignedTask>> {
        let mut command = redis::cmd("GET");
        command.arg(&slot.0);
        let json = log_failure(self.redis.run::<Option<String>>(&command).await)??;
        serde_json::from_str(&json).ok()
    }

    /// Stores the list in the slot.
    pub async fn write(&self, slot: &CacheSlot, tasks: &[AssignedTask]) {
        let Ok(json) = serde_json::to_string(tasks) else {
            return;
        };
        let mut command = redis::cmd("SET");
        command
            .arg(&slot.0)
            .arg(json)
            .arg("EX")
            .arg(self.ttl.as_secs());
        log_failure(self.redis.run::<()>(&command).await);
    }

    /// Makes the users' cached lists unreachable. Call it after the database commit.
    ///
    /// If Redis fails, this process stops using those lists until it has cleared them.
    pub async fn invalidate(&self, user_ids: impl IntoIterator<Item = Uuid>) {
        let user_ids: Vec<Uuid> = user_ids.into_iter().collect();
        if user_ids.is_empty() {
            return;
        }
        let request_id = Uuid::new_v4();
        self.uncleared()
            .extend(user_ids.iter().map(|user_id| (*user_id, request_id)));
        // The second try covers a connection that dropped while idle.
        if self.clear(&user_ids, request_id).await.is_err()
            && let Err(error) = self.clear(&user_ids, request_id).await
        {
            tracing::error!(%error, "cache not cleared, reading from the database until it is");
        }
    }

    /// Replaces the users' version tokens, then forgets that this request was open.
    async fn clear(&self, user_ids: &[Uuid], request_id: Uuid) -> RedisResult<()> {
        let mut pipeline = redis::pipe();
        for user_id in user_ids {
            pipeline
                .cmd("SET")
                .arg(self.version_key(*user_id))
                .arg(Uuid::new_v4().to_string())
                .arg("EX")
                .arg(self.version_ttl_seconds());
        }
        self.redis.run_all::<()>(&pipeline).await?;
        let mut uncleared = self.uncleared();
        for user_id in user_ids {
            // A newer request for the same user has to be cleared on its own.
            if uncleared.get(user_id) == Some(&request_id) {
                uncleared.remove(user_id);
            }
        }
        Ok(())
    }

    /// Returns the users whose lists still have to be cleared.
    fn uncleared(&self) -> MutexGuard<'_, HashMap<Uuid, Uuid>> {
        self.uncleared
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns the key holding the user's version token.
    fn version_key(&self, user_id: Uuid) -> String {
        self.redis.key(format_args!("my-tasks-version:{user_id}"))
    }

    /// Returns the token lifetime. Losing a token early only causes a miss.
    fn version_ttl_seconds(&self) -> u64 {
        self.ttl.as_secs() * 2
    }
}

/// Logs a Redis failure and turns the result into an option.
fn log_failure<T>(result: RedisResult<T>) -> Option<T> {
    result
        .inspect_err(|error| tracing::warn!(%error, "task cache unavailable"))
        .ok()
}
