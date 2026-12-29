//! Random tokens for invites and sessions, and their hashes.

use sha2::{Digest, Sha256};

/// Returns 256 random bits from a cryptographically secure generator, as 64 hex characters.
pub fn generate() -> String {
    rand::random::<[u8; 32]>()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Returns the SHA-256 of the token text. A random 256-bit token needs no salt or slow hash.
pub fn hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_64_hex_characters_and_differ() {
        let (first, second) = (generate(), generate());
        assert_eq!(first.len(), 64);
        assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(first, second);
        assert_ne!(hash(&first), hash(&second));
    }
}
