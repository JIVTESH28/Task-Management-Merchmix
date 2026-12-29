//! Settings read from the environment and checked once at startup.

use std::{fmt::Display, net::IpAddr, str::FromStr, time::Duration};

use anyhow::{Context, Result, ensure};

const SAMPLE_SECRET_MARKER: &str = "change-me";
const MIN_SECRET_BYTES: usize = 32;

/// Where the server is running. Anything that is not development is treated as production.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Development,
    Production,
}

/// Every setting the server needs.
#[derive(Clone)]
pub struct Config {
    pub environment: Environment,
    pub host: IpAddr,
    pub port: u16,
    pub request_read_timeout: Duration,
    pub cors_origins: Vec<String>,
    pub database_url: String,
    pub db_max_connections: u32,
    pub db_min_connections: u32,
    pub db_acquire_timeout: Duration,
    pub redis_url: String,
    pub redis_key_prefix: String,
    pub cache_ttl: Duration,
    pub jwt_secret: String,
    pub jwt_ttl: Duration,
    pub refresh_ttl: Duration,
    pub otp_hmac_secret: String,
    pub otp_ttl: Duration,
    pub otp_max_attempts: i32,
    pub seed_admin_password: Option<String>,
    pub seed_bond_password: Option<String>,
}

impl Config {
    /// Builds the config from process environment variables, or explains what is wrong.
    pub fn from_env() -> Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Builds the config from any key lookup. Empty values count as missing.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let env = Lookup(|key: &str| lookup(key).filter(|value| !value.trim().is_empty()));
        let config = Self {
            environment: match env.or("APP_ENV", "production".to_owned())?.as_str() {
                "development" => Environment::Development,
                _ => Environment::Production,
            },
            host: env.or("APP_HOST", IpAddr::from([127, 0, 0, 1]))?,
            port: env.or("APP_PORT", 8080)?,
            request_read_timeout: env.seconds("REQUEST_READ_TIMEOUT_SECS", 10)?,
            cors_origins: split_list(&env.or("CORS_ORIGINS", String::new())?),
            database_url: env.required("DATABASE_URL")?,
            db_max_connections: env.or("DB_MAX_CONNECTIONS", 25)?,
            db_min_connections: env.or("DB_MIN_CONNECTIONS", 5)?,
            db_acquire_timeout: env.seconds("DB_ACQUIRE_TIMEOUT_SECS", 5)?,
            redis_url: env.required("REDIS_URL")?,
            redis_key_prefix: env.or("REDIS_KEY_PREFIX", "taskapp:".to_owned())?,
            cache_ttl: env.seconds("CACHE_TTL_SECS", 60)?,
            jwt_secret: env.required("JWT_SECRET")?,
            jwt_ttl: env.seconds("JWT_TTL_SECS", 900)?,
            refresh_ttl: env.seconds("REFRESH_TTL_SECS", 604_800)?,
            otp_hmac_secret: env.required("OTP_HMAC_SECRET")?,
            otp_ttl: env.seconds("OTP_TTL_SECS", 300)?,
            otp_max_attempts: env.or("OTP_MAX_ATTEMPTS", 5)?,
            seed_admin_password: env.get("SEED_ADMIN_PASSWORD"),
            seed_bond_password: env.get("SEED_BOND_PASSWORD"),
        };
        config.validate()?;
        Ok(config)
    }

    /// Reports whether development-only features are switched on.
    pub fn is_development(&self) -> bool {
        self.environment == Environment::Development
    }

    /// Rejects unusable limits, short secrets, and sample secrets outside development.
    fn validate(&self) -> Result<()> {
        ensure!(
            self.db_max_connections > 0 && self.db_min_connections <= self.db_max_connections,
            "DB_MAX_CONNECTIONS must be at least 1 and not below DB_MIN_CONNECTIONS"
        );
        ensure!(
            self.otp_max_attempts > 0,
            "OTP_MAX_ATTEMPTS must be at least 1"
        );
        for (name, secret) in [
            ("JWT_SECRET", &self.jwt_secret),
            ("OTP_HMAC_SECRET", &self.otp_hmac_secret),
        ] {
            ensure!(
                secret.len() >= MIN_SECRET_BYTES,
                "{name} must be at least {MIN_SECRET_BYTES} bytes"
            );
            ensure!(
                self.is_development() || !secret.contains(SAMPLE_SECRET_MARKER),
                "{name} still has the sample value. Set a real secret outside development"
            );
        }
        Ok(())
    }
}

/// Typed access to a key lookup.
struct Lookup<F>(F);

impl<F: Fn(&str) -> Option<String>> Lookup<F> {
    /// Returns the raw value, or None when it is missing.
    fn get(&self, key: &str) -> Option<String> {
        (self.0)(key)
    }

    /// Returns the raw value, or an error naming the missing key.
    fn required(&self, key: &str) -> Result<String> {
        self.get(key).with_context(|| format!("{key} is not set"))
    }

    /// Returns the parsed value, or the default when the key is missing.
    fn or<T>(&self, key: &str, default: T) -> Result<T>
    where
        T: FromStr,
        T::Err: Display,
    {
        self.get(key).map_or(Ok(default), |value| {
            value
                .trim()
                .parse()
                .map_err(|error| anyhow::anyhow!("{key} is invalid: {error}"))
        })
    }

    /// Returns a positive number of seconds as a duration.
    fn seconds(&self, key: &str, default: u32) -> Result<Duration> {
        let seconds = self.or(key, default)?;
        ensure!(seconds > 0, "{key} must be at least 1");
        Ok(Duration::from_secs(seconds.into()))
    }
}

/// Splits a comma-separated value into trimmed, non-empty parts.
fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Loads a valid config with the given overrides applied on top.
    fn load(overrides: &[(&str, &str)]) -> Result<Config> {
        Config::from_lookup(|key| {
            let base = match key {
                "DATABASE_URL" => Some("postgres://localhost/test"),
                "REDIS_URL" => Some("redis://localhost"),
                "JWT_SECRET" | "OTP_HMAC_SECRET" => Some("0123456789abcdef0123456789abcdef"),
                _ => None,
            };
            overrides
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| *value)
                .or(base)
                .map(str::to_owned)
        })
    }

    #[test]
    fn missing_environment_means_production() {
        assert!(!load(&[]).unwrap().is_development());
        assert!(
            load(&[("APP_ENV", "development")])
                .unwrap()
                .is_development()
        );
    }

    #[test]
    fn sample_secrets_are_refused_outside_development() {
        let sample = "local-only-change-me-0123456789abcdef0123456789";
        for key in ["JWT_SECRET", "OTP_HMAC_SECRET"] {
            assert!(load(&[("APP_ENV", "production"), (key, sample)]).is_err());
            assert!(load(&[("APP_ENV", "staging"), (key, sample)]).is_err());
            assert!(load(&[("APP_ENV", "development"), (key, sample)]).is_ok());
        }
    }

    #[test]
    fn bad_values_are_refused() {
        for (key, value) in [
            ("JWT_SECRET", "short"),
            ("DATABASE_URL", ""),
            ("APP_PORT", "not-a-port"),
            ("DB_MAX_CONNECTIONS", "0"),
            ("CACHE_TTL_SECS", "0"),
            ("OTP_MAX_ATTEMPTS", "0"),
        ] {
            assert!(load(&[(key, value)]).is_err(), "{key}={value}");
        }
    }

    #[test]
    fn origins_are_split_and_trimmed() {
        assert_eq!(
            split_list(" http://a , ,http://b"),
            ["http://a", "http://b"]
        );
    }
}
