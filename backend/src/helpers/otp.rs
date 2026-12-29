//! One-time login codes and their keyed hashes.

use hmac::{Hmac, KeyInit, Mac};
use rand::RngExt;
use sha2::Sha256;
use uuid::Uuid;

/// Returns a random six-digit code from a cryptographically secure generator.
pub fn generate_code() -> String {
    format!("{:06}", rand::rng().random_range(0..1_000_000))
}

/// Returns HMAC-SHA256(secret, challenge ID + code).
pub fn hash_code(secret: &str, challenge_id: Uuid, code: &str) -> [u8; 32] {
    Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .expect("HMAC accepts keys of any length")
        .chain_update(challenge_id.as_bytes())
        .chain_update(code.as_bytes())
        .finalize()
        .into_bytes()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_six_digits() {
        for _ in 0..1_000 {
            let code = generate_code();
            assert!(code.len() == 6 && code.bytes().all(|byte| byte.is_ascii_digit()));
        }
    }

    #[test]
    fn hash_depends_on_secret_challenge_and_code() {
        let (id, other_id) = (Uuid::new_v4(), Uuid::new_v4());
        let base = hash_code("secret", id, "123456");
        assert_eq!(base, hash_code("secret", id, "123456"));
        assert_ne!(base, hash_code("other", id, "123456"));
        assert_ne!(base, hash_code("secret", other_id, "123456"));
        assert_ne!(base, hash_code("secret", id, "123457"));
    }
}
