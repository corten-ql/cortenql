//! Estimates how much memory a cached document takes.
//!
//! The text of a request says little about that: `n n n` takes several hundred times the memory of its text, a comment
//! about three times. A cache that only counts its entries can therefore be filled with gigabytes by a few megabytes
//! of requests. The factors here were measured on documents of many kinds, and are rather too high than too low.
//!
//! The keys of these caches are hashes. moka keeps the keys of evicted entries for a while, without counting them, and
//! the text of a request can be megabytes long.
use sha2::{Digest, Sha256};

/// An entry of a cache with its weight.
#[derive(Clone)]
pub(crate) struct Weighed<T> {
    /// What is cached.
    pub(crate) value: T,
    /// About how many bytes `value` takes.
    pub(crate) weight: u32,
}

/// Stands for texts as the key of a cache. Nobody can make two texts with the same hash (SHA-256).
pub(crate) fn text_key(texts: &[&str]) -> [u8; 32] {
    let mut hash = Sha256::new();
    for text in texts {
        hash.update(text.len().to_le_bytes());
        hash.update(text);
    }
    hash.finalize().into()
}

/// What the parsed and validated document of this text takes, in bytes.
pub(crate) fn document_weight(text: &str) -> u32 {
    to_weight(3 * text.len() + 250 * tokens(text))
}

/// Never zero, since an entry of a cache takes some memory of its own.
fn to_weight(bytes: usize) -> u32 {
    u32::try_from(bytes.saturating_add(1_000)).unwrap_or(u32::MAX)
}

/// About how many tokens the text has. Words in strings and comments count too.
fn tokens(text: &str) -> usize {
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let mut previous = b' ';
    let mut count = 0;
    for byte in text.bytes() {
        let is_ignored = byte.is_ascii_whitespace() || byte == b',';
        if !is_ignored && !(is_word(byte) && is_word(previous)) {
            count += 1;
        }
        previous = byte;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_words_and_punctuation() {
        assert_eq!(9, tokens("{ user_1(id: 5, name:$n) }") - 3);
        assert_eq!(1, tokens(&"x".repeat(1_000)));
    }
}
