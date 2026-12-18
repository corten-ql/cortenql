use std::collections::HashMap;
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, LazyLock, OnceLock};

use apollo_compiler::collections::IndexMap;
use apollo_compiler::Name;

use super::MatPath;
use crate::runtime::execution::object_engine_result::Key;

/// The fields of one object type, each with what is selected below it.
pub type Fields = IndexMap<Key, KeyTree>;

/// What is selected on an object, by its possible object types. Cheap to clone.
///
/// Subtrees can be shared, so in memory this can be much smaller than the tree it stands for. The
/// operations below therefore remember what they did for a subtree. A type without fields is kept,
/// and makes the tree different from one without that type.
#[derive(Clone)]
pub struct KeyTree(Arc<Inner>);

struct Inner {
    by_type: IndexMap<Name, Arc<Fields>>,
    hash: OnceLock<u64>,
    pruned: OnceLock<Pruned>,
}
enum Pruned {
    /// There is nothing to prune.
    Same,
    Other(KeyTree),
}

/// Results for pairs of subtrees. One shared subtree can meet several others, so both count.
type PairMemo<T> = HashMap<(*const Inner, *const Inner), T>;

impl KeyTree {
    pub fn new(by_type: impl IntoIterator<Item = (Name, Fields)>) -> Self {
        Self::shared(by_type.into_iter().map(|(name, fields)| (name, Arc::new(fields))).collect())
    }

    fn shared(by_type: IndexMap<Name, Arc<Fields>>) -> Self {
        Self(Arc::new(Inner { by_type, hash: OnceLock::new(), pruned: OnceLock::new() }))
    }

    pub fn empty() -> Self {
        static EMPTY: LazyLock<KeyTree> = LazyLock::new(|| KeyTree::shared(IndexMap::default()));
        EMPTY.clone()
    }

    /// Whether there are no types at all.
    pub fn is_empty(&self) -> bool {
        self.0.by_type.is_empty()
    }

    /// Whether both are the same tree in memory.
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Tells trees in memory apart.
    pub(crate) fn address(&self) -> usize {
        Arc::as_ptr(&self.0) as usize
    }

    pub fn keys_by_type(&self) -> &IndexMap<Name, Arc<Fields>> {
        &self.0.by_type
    }

    fn pair(&self, other: &Self) -> (*const Inner, *const Inner) {
        (Arc::as_ptr(&self.0), Arc::as_ptr(&other.0))
    }

    /// Whether `other` has everything that this has. The same as an empty difference, but cheaper.
    pub fn is_covered_by(&self, other: &Self) -> bool {
        self.covered_by(other, &mut PairMemo::new())
    }

    fn covered_by(&self, other: &Self, memo: &mut PairMemo<bool>) -> bool {
        if self.same(other) || self.is_empty() {
            return true;
        }
        if other.is_empty() {
            return false;
        }
        if let Some(known) = memo.get(&self.pair(other)) {
            return *known;
        }
        let result = self.0.by_type.iter().all(|(name, fields)| {
            other.0.by_type.get(name).is_some_and(|others| {
                fields.iter().all(|(key, sub)| others.get(key).is_some_and(|other| sub.covered_by(other, memo)))
            })
        });
        memo.insert(self.pair(other), result);
        result
    }

    /// What this has and `other` does not.
    pub fn minus(&self, other: &Self) -> Self {
        self.minus_with(other, &mut PairMemo::new())
    }

    fn minus_with(&self, other: &Self, memo: &mut PairMemo<Self>) -> Self {
        if self.same(other) {
            return Self::empty();
        }
        if self.is_empty() || other.is_empty() {
            return self.clone();
        }
        if let Some(known) = memo.get(&self.pair(other)) {
            return known.clone();
        }
        let mut by_type = IndexMap::default();
        for (name, fields) in &self.0.by_type {
            let Some(others) = other.0.by_type.get(name) else {
                by_type.insert(name.clone(), fields.clone());
                continue;
            };
            let mut needed = Fields::default();
            for (key, sub) in &**fields {
                let Some(other) = others.get(key) else {
                    needed.insert(key.clone(), sub.clone());
                    continue;
                };
                let sub = sub.minus_with(other, memo);
                if !sub.is_empty() {
                    needed.insert(key.clone(), sub);
                }
            }
            if !needed.is_empty() {
                by_type.insert(name.clone(), Arc::new(needed));
            }
        }
        let result = Self::shared(by_type);
        memo.insert(self.pair(other), result.clone());
        result
    }

    /// What this or `other` has.
    pub fn plus(&self, other: &Self) -> Self {
        self.plus_with(other, &mut PairMemo::new())
    }

    fn plus_with(&self, other: &Self, memo: &mut PairMemo<Self>) -> Self {
        if self.same(other) || other.is_empty() {
            return self.clone();
        }
        if self.is_empty() {
            return other.clone();
        }
        if let Some(known) = memo.get(&self.pair(other)) {
            return known.clone();
        }
        let mut by_type = self.0.by_type.clone();
        for (name, others) in &other.0.by_type {
            let Some(fields) = by_type.get_mut(name) else {
                by_type.insert(name.clone(), others.clone());
                continue;
            };
            let mut merged = Fields::clone(fields);
            for (key, other) in &**others {
                let sub = merged.get(key).map_or_else(|| other.clone(), |sub| sub.plus_with(other, memo));
                merged.insert(key.clone(), sub);
            }
            *fields = Arc::new(merged);
        }
        let result = Self::shared(by_type);
        memo.insert(self.pair(other), result.clone());
        result
    }

    /// What both this and `other` have.
    pub fn intersect(&self, other: &Self) -> Self {
        self.intersect_with(other, &mut PairMemo::new())
    }

    fn intersect_with(&self, other: &Self, memo: &mut PairMemo<Self>) -> Self {
        if self.same(other) || self.is_empty() {
            return self.clone();
        }
        if other.is_empty() {
            return other.clone();
        }
        if let Some(known) = memo.get(&self.pair(other)) {
            return known.clone();
        }
        let result = self.filter_map(|name, fields| {
            let others = other.0.by_type.get(name)?;
            Some(filter_map_fields(fields, |key, sub| Some(sub.intersect_with(others.get(key)?, memo))))
        });
        memo.insert(self.pair(other), result.clone());
        result
    }

    /// Replaces or removes the fields of each type. Gives this same tree if nothing changes.
    fn filter_map(&self, mut change: impl FnMut(&Name, &Arc<Fields>) -> Option<Arc<Fields>>) -> Self {
        let mut is_changed = false;
        let mut by_type = IndexMap::default();
        for (name, fields) in &self.0.by_type {
            let changed = change(name, fields);
            is_changed |= changed.as_ref().is_none_or(|changed| !Arc::ptr_eq(changed, fields));
            by_type.extend(changed.map(|changed| (name.clone(), changed)));
        }
        if is_changed {
            Self::shared(by_type)
        } else {
            self.clone()
        }
    }

    /// What is selected below this field, or an empty tree.
    pub fn subtree_for_key(&self, type_name: &str, key: &Key) -> Self {
        let subtree = self.0.by_type.get(type_name).and_then(|fields| fields.get(key));
        subtree.cloned().unwrap_or_else(Self::empty)
    }

    /// What is selected on the object at the end of the path.
    pub fn subtree_at(&self, path: &MatPath) -> Self {
        let mut subtree = self.clone();
        let mut parent_type = &path.root_type;
        for segment in &path.segments {
            subtree = subtree.subtree_for_key(parent_type, &segment.key);
            parent_type = &segment.object_type;
        }
        subtree
    }

    pub fn contains_key(&self, type_name: &str, key: &Key) -> bool {
        self.0.by_type.get(type_name).is_some_and(|fields| fields.contains_key(key))
    }

    /// The response keys on an object of this type, without those of nested objects.
    #[cfg(test)]
    pub(crate) fn response_keys_for_type(&self, type_name: &str) -> apollo_compiler::collections::IndexSet<Name> {
        let fields = self.0.by_type.get(type_name).into_iter().flat_map(|fields| fields.keys());
        fields.map(|key| key.response_key().clone()).collect()
    }

    /// A tree with just this field, and this tree below it.
    pub fn wrapped_in(&self, type_name: Name, key: Key) -> Self {
        Self::new([(type_name, Fields::from_iter([(key, self.clone())]))])
    }

    /// Applies the filter to all levels.
    pub fn filter(&self, filter: &dyn KeyTreeFilter) -> Self {
        if filter.keeps_all() {
            return self.clone();
        }
        self.filter_with(filter, true, &mut HashMap::new())
    }

    fn filter_with(&self, filter: &dyn KeyTreeFilter, top_level: bool, memo: &mut HashMap<*const Inner, Self>) -> Self {
        // A filter can treat the top level differently, so only other results can be used again.
        if let Some(known) = memo.get(&Arc::as_ptr(&self.0)).filter(|_| !top_level) {
            return known.clone();
        }
        let result = self.filter_map(|name, fields| {
            Some(filter_map_fields(fields, |key, sub| match filter.apply(name, key, top_level) {
                FilterResult::Drop => None,
                FilterResult::KeepWithoutChildren if sub.is_empty() => Some(sub.clone()),
                FilterResult::KeepWithoutChildren => Some(Self::empty()),
                FilterResult::KeepAndRecurse => Some(sub.filter_with(filter, false, memo)),
            }))
        });
        if !top_level {
            memo.insert(Arc::as_ptr(&self.0), result.clone());
        }
        result
    }

    /// Removes the types without fields from all levels. The result is remembered.
    pub fn without_empty_type_branches(&self) -> Self {
        let pruned = self.0.pruned.get_or_init(|| {
            let pruned = self.filter_map(|_, fields| {
                let prune = |_: &Key, sub: &Self| Some(sub.without_empty_type_branches());
                (!fields.is_empty()).then(|| filter_map_fields(fields, prune))
            });
            if pruned.same(self) {
                return Pruned::Same;
            }
            let _ = pruned.0.pruned.set(Pruned::Same);
            Pruned::Other(pruned)
        });
        match pruned {
            Pruned::Same => self.clone(),
            Pruned::Other(pruned) => pruned.clone(),
        }
    }

    /// The same for equal trees, whatever the order of their fields. Remembered.
    fn hash_value(&self) -> u64 {
        fn hash(value: impl Hash) -> u64 {
            let mut hasher = DefaultHasher::new();
            value.hash(&mut hasher);
            hasher.finish()
        }
        *self.0.hash.get_or_init(|| {
            let types = self.0.by_type.iter().map(|(name, fields)| {
                let fields = fields.iter().map(|(key, sub)| hash((key, sub.hash_value())));
                hash((name, fields.fold(0, u64::wrapping_add)))
            });
            types.fold(0, u64::wrapping_add)
        })
    }

    fn equal_to(&self, other: &Self, memo: &mut PairMemo<bool>) -> bool {
        if self.same(other) {
            return true;
        }
        if self.hash_value() != other.hash_value() {
            return false;
        }
        if let Some(known) = memo.get(&self.pair(other)) {
            return *known;
        }
        let (types, other_types) = (&self.0.by_type, &other.0.by_type);
        let result = types.len() == other_types.len()
            && types.iter().all(|(name, fields)| {
                other_types.get(name).is_some_and(|others| {
                    let mut entries = fields.iter();
                    fields.len() == others.len()
                        && entries.all(|(key, sub)| others.get(key).is_some_and(|other| sub.equal_to(other, memo)))
                })
            });
        memo.insert(self.pair(other), result);
        result
    }
}

/// Replaces or removes each field. Gives the same fields if nothing changes.
fn filter_map_fields(fields: &Arc<Fields>, mut change: impl FnMut(&Key, &KeyTree) -> Option<KeyTree>) -> Arc<Fields> {
    let mut is_changed = false;
    let mut result = Fields::default();
    for (key, sub) in &**fields {
        let changed = change(key, sub);
        is_changed |= changed.as_ref().is_none_or(|changed| !changed.same(sub));
        result.extend(changed.map(|changed| (key.clone(), changed)));
    }
    if is_changed {
        Arc::new(result)
    } else {
        fields.clone()
    }
}

impl PartialEq for KeyTree {
    fn eq(&self, other: &Self) -> bool {
        self.equal_to(other, &mut PairMemo::new())
    }
}
impl Eq for KeyTree {}
impl Hash for KeyTree {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash_value());
    }
}
/// Only shows the first level, since trees can be large.
impl Default for KeyTree {
    fn default() -> Self {
        Self::empty()
    }
}
impl fmt::Debug for KeyTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let types = self.0.by_type.iter().map(|(name, fields)| {
            let keys: Vec<_> = fields.keys().map(|key| key.response_key().as_str()).collect();
            format!("{name}={{{}}}", keys.join(", "))
        });
        write!(f, "KeyTree({})", types.collect::<Vec<_>>().join(", "))
    }
}

/// From most to least restrictive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FilterResult {
    Drop,
    KeepWithoutChildren,
    KeepAndRecurse,
}

/// Decides which fields [`KeyTree::filter`] keeps. Closures implement it.
pub trait KeyTreeFilter: Send + Sync {
    fn apply(&self, type_name: &Name, key: &Key, top_level: bool) -> FilterResult;
    fn keeps_all(&self) -> bool {
        false
    }
}
impl<F: Fn(&Name, &Key, bool) -> FilterResult + Send + Sync> KeyTreeFilter for F {
    fn apply(&self, type_name: &Name, key: &Key, top_level: bool) -> FilterResult {
        self(type_name, key, top_level)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct KeepAll;
impl KeyTreeFilter for KeepAll {
    fn apply(&self, _: &Name, _: &Key, _: bool) -> FilterResult {
        FilterResult::KeepAndRecurse
    }
    fn keeps_all(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DropAll;
impl KeyTreeFilter for DropAll {
    fn apply(&self, _: &Name, _: &Key, _: bool) -> FilterResult {
        FilterResult::Drop
    }
}

/// Takes the more restrictive of both results.
pub fn and(left: Arc<dyn KeyTreeFilter>, right: Arc<dyn KeyTreeFilter>) -> Arc<dyn KeyTreeFilter> {
    Arc::new(move |type_name: &Name, key: &Key, top_level: bool| match left.apply(type_name, key, top_level) {
        FilterResult::Drop => FilterResult::Drop,
        result => result.min(right.apply(type_name, key, top_level)),
    })
}

/// Takes the less restrictive of both results.
pub fn or(left: Arc<dyn KeyTreeFilter>, right: Arc<dyn KeyTreeFilter>) -> Arc<dyn KeyTreeFilter> {
    Arc::new(move |type_name: &Name, key: &Key, top_level: bool| match left.apply(type_name, key, top_level) {
        FilterResult::KeepAndRecurse => FilterResult::KeepAndRecurse,
        result => result.max(right.apply(type_name, key, top_level)),
    })
}
