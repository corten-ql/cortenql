//! A map that is cheap to combine.
//!
//! Used where many small maps are merged again and again, and most of the results are never read.
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, OnceLock};

/// An immutable map from `K` to `V`.
///
/// Merging takes constant time, because the result only refers to both parts. The first lookup after
/// a merge goes through all entries. Cheap to clone. The default is the empty index.
pub struct Index<K, V> {
    entries: Option<Arc<Entries<K, V>>>,
}

/// What a non-empty index holds.
enum Entries<K, V> {
    /// One entry.
    Single(K, V),
    /// Two indexes, where `overrides` wins. `flattened` is the merged map, built by the first lookup.
    Composite { base: Index<K, V>, overrides: Index<K, V>, flattened: OnceLock<HashMap<K, V>> },
    /// Two indexes that are looked at one after the other. `overrides` wins.
    Layered { base: Index<K, V>, overrides: Index<K, V> },
}

impl<K, V> Clone for Index<K, V> {
    fn clone(&self) -> Self {
        Self { entries: self.entries.clone() }
    }
}
impl<K, V> Default for Index<K, V> {
    fn default() -> Self {
        Self { entries: None }
    }
}

impl<K: Eq + Hash + Clone, V: Clone> Index<K, V> {
    /// An index with one entry.
    pub fn single(key: K, value: V) -> Self {
        Self { entries: Some(Arc::new(Entries::Single(key, value))) }
    }

    /// The value for a key. On a merged index the first call builds a hash map of all entries and keeps it.
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut index = self;
        loop {
            match index.entries.as_deref()? {
                Entries::Single(own, value) => return (own == key).then_some(value),
                Entries::Composite { flattened, .. } => return flattened.get_or_init(|| index.flatten()).get(key),
                Entries::Layered { base, overrides } => match overrides.get(key) {
                    Some(value) => return Some(value),
                    None => index = base,
                },
            }
        }
    }

    /// An index that looks in `overrides` first.
    #[must_use]
    pub fn merge(&self, overrides: &Self) -> Self {
        match (&self.entries, &overrides.entries) {
            (None, _) => overrides.clone(),
            (_, None) => self.clone(),
            _ => Self {
                entries: Some(Arc::new(Entries::Composite {
                    base: self.clone(),
                    overrides: overrides.clone(),
                    flattened: OnceLock::new(),
                })),
            },
        }
    }

    /// The same as `merge`, but the hash map of this index is not built again for the result. For a large index that
    /// is combined with many small ones. A lookup goes through all layers.
    #[must_use]
    pub fn layer(&self, overrides: &Self) -> Self {
        match (&self.entries, &overrides.entries) {
            (None, _) => overrides.clone(),
            (_, None) => self.clone(),
            _ => {
                Self { entries: Some(Arc::new(Entries::Layered { base: self.clone(), overrides: overrides.clone() })) }
            }
        }
    }

    /// Merges `overrides` into this index in place.
    pub fn add(&mut self, overrides: &Self) {
        *self = self.merge(overrides);
    }

    /// All entries as one map, where overrides replace the entries of their base.
    ///
    /// Uses its own stack, because an index built entry by entry is as deep as it has entries.
    fn flatten(&self) -> HashMap<K, V> {
        let mut result = HashMap::new();
        let mut to_visit = vec![self];
        while let Some(index) = to_visit.pop() {
            match index.entries.as_deref() {
                None => {}
                Some(Entries::Single(key, value)) => {
                    result.insert(key.clone(), value.clone());
                }
                // The base comes off the stack first, so that the overrides replace its entries.
                Some(Entries::Composite { base, overrides, .. } | Entries::Layered { base, overrides }) => {
                    to_visit.extend([overrides, base]);
                }
            }
        }
        result
    }
}

/// Dropping a deep index must not recurse either.
impl<K, V> Drop for Index<K, V> {
    fn drop(&mut self) {
        let mut to_drop = vec![self.entries.take()];
        while let Some(entries) = to_drop.pop() {
            if let Some(
                Entries::Composite { mut base, mut overrides, .. } | Entries::Layered { mut base, mut overrides },
            ) = entries.and_then(Arc::into_inner)
            {
                to_drop.extend([base.entries.take(), overrides.entries.take()]);
            }
        }
    }
}
