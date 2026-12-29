//! Argon2 password hashing on blocking threads, limited to one job per CPU.

use std::{sync::Arc, thread::available_parallelism};

use anyhow::{Context, Result, anyhow};
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use tokio::{sync::Semaphore, task::spawn_blocking};

use crate::error::{AppError, AppResult};

/// Hashes and verifies passwords without blocking the async runtime.
#[derive(Clone)]
pub struct PasswordService {
    permits: Arc<Semaphore>,
    dummy_hash: Arc<str>,
}

impl PasswordService {
    /// Sizes the limit to the CPU count and prepares the hash used for unknown accounts.
    pub fn new() -> Result<Self> {
        let cpus = available_parallelism().context("cannot read the CPU count")?;
        Ok(Self {
            permits: Arc::new(Semaphore::new(cpus.get())),
            dummy_hash: hash("no account uses this password")?.into(),
        })
    }

    /// Returns the Argon2id hash of the password.
    pub async fn hash(&self, password: String) -> AppResult<String> {
        self.run(move || hash(&password)).await
    }

    /// Checks the password against the stored hash. Without a hash, does equal work and returns false.
    pub async fn verify(&self, password: String, stored: Option<String>) -> AppResult<bool> {
        let dummy = self.dummy_hash.clone();
        self.run(move || {
            let matches = verify(&password, stored.as_deref().unwrap_or(&dummy))?;
            Ok(matches && stored.is_some())
        })
        .await
    }

    /// Runs one hashing job on a blocking thread once a permit is free.
    async fn run<T: Send + 'static>(
        &self,
        job: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> AppResult<T> {
        let permit = self
            .permits
            .clone()
            .acquire_owned()
            .await
            .map_err(|error| AppError::Internal(error.into()))?;
        // The permit moves into the job because a started job keeps running if the request is dropped.
        spawn_blocking(move || {
            let _permit = permit;
            job()
        })
        .await
        .map_err(|error| AppError::Internal(error.into()))?
        .map_err(AppError::Internal)
    }
}

/// Returns a salted Argon2id hash in PHC string form.
fn hash(password: &str) -> Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| anyhow!("cannot hash password: {error}"))
}

/// Reports whether the password matches the PHC string. Errors only on a malformed hash.
fn verify(password: &str, stored: &str) -> Result<bool> {
    let parsed =
        PasswordHash::new(stored).map_err(|error| anyhow!("stored hash is invalid: {error}"))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_the_right_password_verifies() {
        let service = PasswordService::new().unwrap();
        let stored = service.hash("Secret@1".into()).await.unwrap();
        assert!(stored.starts_with("$argon2id$"));
        assert!(
            service
                .verify("Secret@1".into(), Some(stored.clone()))
                .await
                .unwrap()
        );
        assert!(
            !service
                .verify("secret@1".into(), Some(stored))
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn unknown_accounts_never_verify() {
        let service = PasswordService::new().unwrap();
        let dummy_password = "no account uses this password".to_owned();
        assert!(!service.verify(dummy_password, None).await.unwrap());
    }
}
