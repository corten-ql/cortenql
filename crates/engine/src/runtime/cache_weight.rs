//! Estimates how much memory a cached document or query plan takes.
//!
//! The text of a request says little about that: `n n n` takes several hundred times the memory of its text, a comment
//! about three times. A cache that only counts its entries can therefore be filled with gigabytes by a few megabytes
//! of requests. The factors here were measured on documents of many kinds, and are rather too high than too low.
//!
//! The keys of these caches are hashes. moka keeps the keys of evicted entries for a while, without counting them, and
//! the text of a request can be megabytes long.
use std::collections::HashMap;

use apollo_compiler::ast::Selection;
use apollo_compiler::Name;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use sha2::{Digest, Sha256};

/// An entry of a cache with its weight.
#[derive(Clone)]
pub struct Weighed<T> {
    /// What is cached.
    pub value: T,
    /// About how many bytes `value` takes.
    pub weight: u32,
}

/// Stands for texts as the key of a cache. Nobody can make two texts with the same hash (SHA-256).
pub fn text_key(texts: &[&str]) -> [u8; 32] {
    let mut hash = Sha256::new();
    for text in texts {
        hash.update(text.len().to_le_bytes());
        hash.update(text);
    }
    hash.finalize().into()
}

/// What the parsed and validated document of this text takes, in bytes.
pub fn document_weight(text: &str) -> u32 {
    to_weight(3 * text.len() + 250 * tokens(text))
}

/// What the plan for these selections takes, in bytes, with what running it adds to it.
///
/// A plan remembers the fields of each object in the response. A fragment that is spread in several places can therefore
/// count several times: ten fragments that each spread the next one twice stand for a thousand fields.
pub(crate) fn plan_weight<'a>(
    text: &str,
    selections: impl IntoIterator<Item = &'a [Selection]>,
    fragments: &'a FragmentDefinitions,
) -> u32 {
    let mut known = HashMap::new();
    let fields = selections.into_iter().map(|selections| count_fields(selections, fragments, &mut known));
    let fields = fields.fold(0, usize::saturating_add);
    to_weight((2 * text.len() + 500 * tokens(text)).saturating_add(fields.saturating_mul(1_300)))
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

/// The number of fields with every fragment written out where it is spread. `known` has the fragments counted so far.
fn count_fields<'a>(
    selections: &'a [Selection],
    fragments: &'a FragmentDefinitions,
    known: &mut HashMap<&'a Name, usize>,
) -> usize {
    let mut count = 0_usize;
    for selection in selections {
        let below = match selection {
            Selection::Field(field) => count_fields(&field.selection_set, fragments, known).saturating_add(1),
            Selection::InlineFragment(fragment) => count_fields(&fragment.selection_set, fragments, known),
            Selection::FragmentSpread(spread) => {
                match (known.get(&spread.fragment_name), fragments.get(&spread.fragment_name)) {
                    (Some(count), _) => *count,
                    (None, None) => 0,
                    (None, Some(fragment)) => {
                        // A fragment that spreads itself is not valid. This keeps it from going on forever.
                        known.insert(&fragment.name, 0);
                        let count = count_fields(&fragment.selection_set, fragments, known);
                        known.insert(&fragment.name, count);
                        count
                    }
                }
            }
        };
        count = count.saturating_add(below);
    }
    count
}

#[cfg(test)]
mod tests {
    use crate::api::selections_parser::parse_selections;

    use super::*;

    #[test]
    fn fields_of_fragments_count_where_they_are_spread() {
        let count = |text: &str| {
            let parsed = parse_selections("Query", text).unwrap();
            count_fields(&parsed.selections, &parsed.fragments, &mut HashMap::new())
        };
        assert_eq!(4, count("a { b } ... { c { d } }"));
        let doubling = |levels: usize| {
            let fragment = |i| format!("fragment F{i} on Query {{ a {{ ...F{0} }} b {{ ...F{0} }} }} ", i + 1);
            let fragments: String = (0..levels).map(fragment).collect();
            count(&format!("fragment Main on Query {{ ...F0 }} {fragments} fragment F{levels} on Query {{ c }}"))
        };
        assert_eq!(2 + 4 + 8 + 8, doubling(3));
        assert_eq!(usize::MAX, doubling(100));
    }

    #[test]
    fn tokens_are_words_and_punctuation() {
        assert_eq!(9, tokens("{ user_1(id: 5, name:$n) }") - 3);
        assert_eq!(1, tokens(&"x".repeat(1_000)));
    }
}
