//! An insertion-ordered set whose intersections share one backing set.
//!
//! [`MaskedSet`] pairs a shared set of values with a [`BitVector`] of the values that are masked out, so
//! intersecting two sets allocates a mask and no new values. `type_relations` keeps the possible object types
//! of each composite type in this form, and the engine narrows them as it enters type conditions.
// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/collections/MaskedSet.kt
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use indexmap::IndexSet;

use crate::bit_vector::BitVector;

/// An insertion-ordered set with cheap intersection. Intersecting shares the values and
/// only builds a new mask of the excluded ones.
pub struct MaskedSet<T> {
    /// A value's position is its index into `exclude`.
    values: Arc<IndexSet<T>>,
    /// Bit `i` is set when the value at position `i` is not a member.
    exclude: Arc<BitVector>,
    /// The number of members, which is the number of clear bits in `exclude`.
    size: usize,
}

impl<T: Eq + Hash> MaskedSet<T> {
    /// A set of `values` in the order given, without duplicates. Panics when there are more than `i32::MAX` values.
    pub fn new(values: impl IntoIterator<Item = T>) -> Self {
        let values: IndexSet<T> = values.into_iter().collect();
        let size = values.len();
        let exclude = BitVector::new(i32::try_from(size).expect("set size fits in an i32"));
        Self { values: Arc::new(values), exclude: Arc::new(exclude), size }
    }

    /// A set with no members.
    pub fn empty() -> Self {
        Self::new([])
    }

    /// The number of members.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Whether the set has no members.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Whether `value` is a member, in constant time.
    pub fn contains(&self, value: &T) -> bool {
        self.values.get_index_of(value).is_some_and(|i| !self.exclude.get(i))
    }

    /// The values that are not excluded, in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.values.iter().enumerate().filter(|(i, _)| !self.exclude.get(*i)).map(|(_, v)| v)
    }

    /// The logical intersection, in the order of `self`.
    ///
    /// The result shares the backing values of `self`, so it can be intersected again cheaply. Two sets built
    /// separately can still be intersected; only the cost differs.
    pub fn intersect(&self, other: &Self) -> Self {
        if Arc::ptr_eq(&self.values, &other.values) && self.exclude == other.exclude {
            return self.clone();
        }
        if self.is_empty() || other.is_empty() {
            return Self::empty();
        }
        // Iterate the smaller set for speed, but always build the mask for `self`.
        let (smaller, larger) = if self.size <= other.size { (self, other) } else { (other, self) };
        let mut exclude = BitVector::new(-(self.values.len() as i32));
        let mut size = 0;
        for v in smaller.iter().filter(|v| larger.contains(v)) {
            exclude.clear(self.values.get_index_of(v).expect("v is in both sets"));
            size += 1;
        }
        if size == 0 {
            return Self::empty();
        }
        Self { values: self.values.clone(), exclude: Arc::new(exclude), size }
    }
}

/// Cloning shares the values and the mask.
impl<T> Clone for MaskedSet<T> {
    fn clone(&self) -> Self {
        Self { values: self.values.clone(), exclude: self.exclude.clone(), size: self.size }
    }
}
/// Upstream compares `toList()`, so order matters.
impl<T: Eq + Hash> PartialEq for MaskedSet<T> {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.iter().eq(other.iter())
    }
}
impl<T: Eq + Hash> Eq for MaskedSet<T> {}
impl<T: Eq + Hash> Hash for MaskedSet<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.size.hash(state);
        self.iter().for_each(|v| v.hash(state));
    }
}
impl<T: Eq + Hash + fmt::Debug> fmt::Debug for MaskedSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
