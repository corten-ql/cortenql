// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/string/ToolsStringExtensions.kt
use sha2::{Digest, Sha256};

/// The SHA-256 of a string's UTF-8 bytes, or of a byte slice, in lowercase hexadecimal.
pub fn sha256_hash(value: impl AsRef<[u8]>) -> String {
    Sha256::digest(value).iter().map(|b| format!("{b:02x}")).collect()
}

/// Uppercases a leading ASCII letter. Other first characters are left alone.
pub fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    chars.next().map_or_else(String::new, |c| c.to_ascii_uppercase().to_string() + chars.as_str())
}

/// Lowercases the first character. Unlike [`capitalize`], not limited to ASCII.
pub fn decapitalize(value: &str) -> String {
    let mut chars = value.chars();
    chars.next().map_or_else(String::new, |c| c.to_lowercase().to_string() + chars.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Digests from FIPS 180-2 and the empty-input constant.
    #[test]
    fn test_sha256_hash() {
        assert_eq!(
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            sha256_hash("abc")
        );
        assert_eq!(
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            sha256_hash([])
        );
    }

    #[test]
    fn changes_only_the_first_character() {
        assert_eq!(["", "AbC", "éa"], ["", "abC", "éa"].map(|s| capitalize(s)).each_ref().map(|s| s.as_str()));
        assert_eq!(["", "aBC", "éA"], ["", "ABC", "ÉA"].map(|s| decapitalize(s)).each_ref().map(|s| s.as_str()));
    }
}
