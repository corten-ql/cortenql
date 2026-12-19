//! Hashes for names that the engine derives from text, such as the alias of a root field reference.
// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/string/ToolsStringExtensions.kt
use sha2::{Digest, Sha256};

/// The SHA-256 of a string's UTF-8 bytes, or of a byte slice, in lowercase hexadecimal.
pub fn sha256_hash(value: impl AsRef<[u8]>) -> String {
    Sha256::digest(value).iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Digests from FIPS 180-2 and the empty-input constant.
    #[test]
    fn test_sha256_hash() {
        assert_eq!("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", sha256_hash("abc"));
        assert_eq!("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", sha256_hash([]));
    }
}
