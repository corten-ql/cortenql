//! Splits values into groups without duplicate keys, for batches that must not have an ID twice.
use std::collections::HashMap;
use std::hash::Hash;

/// Splits the values into as few groups as possible, so that no key occurs twice in a group. Keeps
/// the order within a group.
pub fn partition_by_unique_key<T, K: Eq + Hash>(
    values: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
) -> Vec<Vec<T>> {
    let mut groups: Vec<Vec<T>> = Vec::new();
    let mut occurrences = HashMap::new();
    for value in values {
        let occurrence = occurrences.entry(key(&value)).or_insert(0);
        if *occurrence == groups.len() {
            groups.push(Vec::new());
        }
        groups[*occurrence].push(value);
        *occurrence += 1;
    }
    groups
}
