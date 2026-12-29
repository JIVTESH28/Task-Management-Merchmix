//! Stand-in for email delivery. Readable codes exist only in development.

use std::time::Duration;

use uuid::Uuid;

use super::redis::RedisStore;

/// Delivers login codes. Holds readable copies for the development email log.
#[derive(Clone)]
pub struct Mailbox {
    redis: RedisStore,
    code_ttl: Duration,
    development: bool,
}

impl Mailbox {
    /// Creates a mailbox. Outside development it never stores or prints a code.
    pub fn new(redis: RedisStore, code_ttl: Duration, development: bool) -> Self {
        Self {
            redis,
            code_ttl,
            development,
        }
    }

    /// Keeps the readable code in Redis until it expires. Does nothing outside development.
    pub async fn hold_code(&self, challenge_id: Uuid, code: &str) {
        if !self.development {
            return;
        }
        let mut command = redis::cmd("SET");
        command
            .arg(self.code_key(challenge_id))
            .arg(code)
            .arg("EX")
            .arg(self.code_ttl.as_secs());
        if let Err(error) = self.redis.run::<()>(&command).await {
            tracing::warn!(%error, "the login code is only available in this console");
        }
    }

    /// Returns the readable code of a challenge, if Redis still has it.
    pub async fn read_code(&self, challenge_id: Uuid) -> Option<String> {
        let mut command = redis::cmd("GET");
        command.arg(self.code_key(challenge_id));
        self.redis
            .run::<Option<String>>(&command)
            .await
            .inspect_err(|error| tracing::warn!(%error, "cannot read the login code"))
            .ok()
            .flatten()
    }

    /// Prints the code to the console in development. Elsewhere, warns that nothing was delivered.
    pub fn announce_code(&self, to_email: &str, code: &str) {
        if self.development {
            tracing::info!("login code for {to_email}: {code}");
        } else {
            tracing::warn!("no email provider is configured, so the login code was not delivered");
        }
    }

    /// Returns the Redis key holding the readable code of a challenge.
    fn code_key(&self, challenge_id: Uuid) -> String {
        self.redis.key(format_args!("dev-code:{challenge_id}"))
    }
}
