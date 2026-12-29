//! JWT access tokens.

use std::{sync::Arc, time::Duration};

use anyhow::Result;
use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

const ISSUER: &str = "taskapp";
const AUDIENCE: &str = "taskapp-api";
const ACCESS: &str = "access";

/// Token contents. They name a user and a session, and the database decides what both may do.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub sid: Uuid,
    pub iss: String,
    pub aud: String,
    pub token_type: String,
    pub iat: i64,
    pub exp: i64,
}

/// Signs and checks access tokens with one HS256 key.
#[derive(Clone)]
pub struct TokenService {
    encoding: Arc<EncodingKey>,
    decoding: Arc<DecodingKey>,
    validation: Arc<Validation>,
}

impl TokenService {
    /// Prepares the keys and the checks.
    pub fn new(secret: &str) -> Result<Self> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        validation.set_issuer(&[ISSUER]);
        validation.set_audience(&[AUDIENCE]);
        validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        Ok(Self {
            encoding: Arc::new(EncodingKey::from_secret(secret.as_bytes())?),
            decoding: Arc::new(DecodingKey::from_secret(secret.as_bytes())?),
            validation: Arc::new(validation),
        })
    }

    /// Returns a signed access token for the user's session that lasts for `ttl`.
    pub fn issue(&self, user_id: Uuid, session_id: Uuid, ttl: Duration) -> AppResult<String> {
        let now = Utc::now();
        self.sign(&Claims {
            sub: user_id,
            sid: session_id,
            iss: ISSUER.into(),
            aud: AUDIENCE.into(),
            token_type: ACCESS.into(),
            iat: now.timestamp(),
            exp: (now + ttl).timestamp(),
        })
    }

    /// Returns the signed form of the claims.
    fn sign(&self, claims: &Claims) -> AppResult<String> {
        encode(&Header::new(Algorithm::HS256), claims, &self.encoding)
            .map_err(|error| AppError::Internal(error.into()))
    }

    /// Returns the claims of a valid, unexpired access token.
    pub fn verify(&self, token: &str) -> AppResult<Claims> {
        decode::<Claims>(token, &self.decoding, &self.validation)
            .ok()
            .map(|data| data.claims)
            .filter(|claims| claims.token_type == ACCESS)
            .ok_or(AppError::Unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "0123456789abcdef0123456789abcdef";
    const MINUTE: Duration = Duration::from_secs(60);

    /// Returns valid claims for a random user and session.
    fn claims() -> Claims {
        let now = Utc::now().timestamp();
        Claims {
            sub: Uuid::new_v4(),
            sid: Uuid::new_v4(),
            iss: ISSUER.into(),
            aud: AUDIENCE.into(),
            token_type: ACCESS.into(),
            iat: now,
            exp: now + 60,
        }
    }

    #[test]
    fn issued_token_round_trips() {
        let service = TokenService::new(SECRET).unwrap();
        let (user_id, session_id) = (Uuid::new_v4(), Uuid::new_v4());
        let token = service.issue(user_id, session_id, MINUTE).unwrap();
        let claims = service.verify(&token).unwrap();
        assert_eq!((claims.sub, claims.sid), (user_id, session_id));
        assert_eq!(claims.exp - claims.iat, 60);
    }

    #[test]
    fn every_claim_is_checked() {
        let service = TokenService::new(SECRET).unwrap();
        assert!(service.verify(&service.sign(&claims()).unwrap()).is_ok());
        let wrong: [fn(&mut Claims); 4] = [
            |claims| claims.iss = "other".into(),
            |claims| claims.aud = "other".into(),
            |claims| claims.token_type = "refresh".into(),
            |claims| claims.exp = claims.iat - 1,
        ];
        for change in wrong {
            let mut claims = claims();
            change(&mut claims);
            assert!(service.verify(&service.sign(&claims).unwrap()).is_err());
        }
    }

    #[test]
    fn foreign_and_unsigned_tokens_are_rejected() {
        let service = TokenService::new(SECRET).unwrap();
        let foreign = TokenService::new(&SECRET.replace('0', "1")).unwrap();
        assert!(service.verify(&foreign.sign(&claims()).unwrap()).is_err());
        let hs512 = Header::new(Algorithm::HS512);
        let token = encode(&hs512, &claims(), &service.encoding).unwrap();
        assert!(service.verify(&token).is_err());
        // Header {"alg":"none"} with an empty signature.
        assert!(service.verify("eyJhbGciOiJub25lIn0.e30.").is_err());
    }
}
