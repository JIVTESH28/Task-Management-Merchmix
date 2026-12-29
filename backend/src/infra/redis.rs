//! Thin Redis access layer: key prefixing, short timeouts and automatic reconnects.

use std::{sync::Arc, time::Duration};

use redis::{
    Cmd, ErrorKind, FromRedisValue, Pipeline, RedisError, RedisResult,
    aio::{ConnectionManager, ConnectionManagerConfig},
};

const TIMEOUT: Duration = Duration::from_millis(500);

/// Shared handle to Redis. Cloning it reuses the same connection.
#[derive(Clone)]
pub struct RedisStore {
    connection: ConnectionManager,
    prefix: Arc<str>,
}

impl RedisStore {
    /// Prepares a connection that opens on first use, so startup works while Redis is down.
    pub fn new(url: &str, prefix: &str) -> RedisResult<Self> {
        let config = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(TIMEOUT))
            .set_response_timeout(Some(TIMEOUT))
            .set_number_of_retries(0);
        let client = redis::Client::open(url)?;
        Ok(Self {
            connection: ConnectionManager::new_lazy_with_config(client, config)?,
            prefix: prefix.into(),
        })
    }

    /// Returns the full Redis key for an application key.
    pub fn key(&self, name: impl std::fmt::Display) -> String {
        format!("{}{name}", self.prefix)
    }

    /// Runs one command and converts the reply, within the timeout.
    pub async fn run<T: FromRedisValue>(&self, command: &Cmd) -> RedisResult<T> {
        let mut connection = self.connection.clone();
        within_timeout(command.query_async(&mut connection)).await
    }

    /// Runs several commands in one round trip and converts the replies, within the timeout.
    pub async fn run_all<T: FromRedisValue>(&self, pipeline: &Pipeline) -> RedisResult<T> {
        let mut connection = self.connection.clone();
        within_timeout(pipeline.query_async(&mut connection)).await
    }

    /// Reports whether Redis answers a ping.
    pub async fn is_up(&self) -> bool {
        self.run::<String>(&redis::cmd("PING")).await.is_ok()
    }
}

/// Bounds the total wait, including any reconnect, and reports a timeout as a Redis error.
async fn within_timeout<T>(work: impl Future<Output = RedisResult<T>>) -> RedisResult<T> {
    tokio::time::timeout(TIMEOUT, work)
        .await
        .unwrap_or_else(|_| Err(RedisError::from((ErrorKind::Io, "Redis timed out"))))
}
