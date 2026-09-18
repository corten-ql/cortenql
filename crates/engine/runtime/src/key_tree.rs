// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/mat/KeyTree.kt
use std::collections::{HashMap, HashSet};
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 11
pub struct KeyTree {
    pub by_type: HashMap<GraphQLObjectType, HashMap<Key, KeyTree>>,
    by_type: HashMap<GraphQLObjectType, HashMap<Key, KeyTree>>,
    cached_hash_code: Option<i32>,
    pruned_form: Option<KeyTree>,
}

impl KeyTree {
    pub fn new(by_type: HashMap<GraphQLObjectType, HashMap<Key, KeyTree>>) -> Self {
        Self { by_type, by_type: snapshot_by_type(by_type), cached_hash_code: None, pruned_form: None }
    }

    pub fn is_empty(&self) -> bool { self.by_type.is_empty() }

    pub fn keys_by_type(&self) -> HashMap<GraphQLObjectType, HashMap<Key, KeyTree>> { self.by_type }

    pub fn is_covered_by(&self, other: KeyTree) -> bool { is_covered_by(other, None) }

    fn is_covered_by(&self, other: KeyTree, memo: Option<PairMemo<bool>>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 43") || is_empty() { return true };
        if other.is_empty() { return false };
        let pairs = memo.unwrap_or_else(|| PairMemo::new());
        return pairs.todo!("translate CallExpression at Kotlin line 46");
    }

    pub fn minus(&self, other: KeyTree) -> KeyTree { minus(other, PairMemo::new()) }

    fn minus(&self, other: KeyTree, memo: PairMemo<KeyTree>) -> KeyTree {
        if todo!("translate BinaryExpression at Kotlin line 63") { return empty };
        if is_empty() || other.is_empty() { return self };
        return memo.todo!("translate CallExpression at Kotlin line 65");
    }

    fn minus_uncached(&self, other: KeyTree, memo: PairMemo<KeyTree>) -> KeyTree {
        let result = HashMap::new();
        todo!("translate ForExpression at Kotlin line 73");
        return KeyTree::new(result);
    }

    pub fn plus(&self, other: KeyTree) -> KeyTree { plus(other, PairMemo::new()) }

    fn plus(&self, other: KeyTree, memo: PairMemo<KeyTree>) -> KeyTree {
        if todo!("translate BinaryExpression at Kotlin line 101") { return self };
        if other.is_empty() { return self };
        if is_empty() { return other };
        return memo.todo!("translate CallExpression at Kotlin line 104");
    }

    fn plus_uncached(&self, other: KeyTree, memo: PairMemo<KeyTree>) -> KeyTree {
        let result = HashMap::new();
        todo!("translate ForExpression at Kotlin line 112");
        return KeyTree::new(result);
    }

    pub fn intersect(&self, other: KeyTree) -> KeyTree { intersect(other, None) }

    fn intersect(&self, other: KeyTree, memo: Option<PairMemo<KeyTree>>) -> KeyTree {
        if todo!("translate BinaryExpression at Kotlin line 137") || is_empty() { return self };
        if other.is_empty() { return other };
        let pairs = memo.unwrap_or_else(|| PairMemo::new());
        return pairs.todo!("translate CallExpression at Kotlin line 140");
    }

    fn intersect_uncached(&self, other: KeyTree, memo: PairMemo<KeyTree>) -> KeyTree {
        let mut result: Option<HashMap<GraphQLObjectType, HashMap<Key, KeyTree>>> = None;
        todo!("translate ForExpression at Kotlin line 149");
        return todo!("translate SafeQualifiedExpression at Kotlin line 175").unwrap_or_else(|| self);
    }

    pub fn subtree_for_key(&self, type_: GraphQLObjectType, key: Key) -> KeyTree { todo!("translate SafeQualifiedExpression at Kotlin line 182").unwrap_or_else(|| empty) }

    pub fn contains_key(&self, type_: GraphQLObjectType, key: Key) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 188") == true }

    pub fn response_keys_for_type(&self, type_: GraphQLObjectType) -> HashSet<String> { todo!("translate SafeQualifiedExpression at Kotlin line 199").unwrap_or_else(|| HashSet::new()) }

    pub fn wrapped_in(&self, type_: GraphQLObjectType, key: Key) -> KeyTree { KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 212"))) }

    pub fn filter(&self, filter: KeyTreeFilter) -> KeyTree { todo!("translate WhenExpression at Kotlin line 216") }

    fn filter_internal(&self, filter: KeyTreeFilter, top_level: bool, memo: IdentityHashMap<KeyTree, KeyTree>) -> KeyTree {
        if !top_level { todo!("translate SafeQualifiedExpression at Kotlin line 227") };
        if is_empty() { return self };
        let mut result: Option<HashMap<GraphQLObjectType, HashMap<Key, KeyTree>>> = None;
        todo!("translate ForExpression at Kotlin line 231");
        return (todo!("translate SafeQualifiedExpression at Kotlin line 258").unwrap_or_else(|| self)).todo!("translate CallExpression at Kotlin line 258");
    }

    pub fn without_empty_type_branches(&self) -> KeyTree {
        todo!("translate SafeQualifiedExpression at Kotlin line 263");
        let mut result: Option<HashMap<GraphQLObjectType, HashMap<Key, KeyTree>>> = None;
        todo!("translate ForExpression at Kotlin line 265");
        let pruned = todo!("translate SafeQualifiedExpression at Kotlin line 284").unwrap_or_else(|| self);
        pruned.pruned_form = pruned;
        self.pruned_form = pruned;
        return pruned;
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 291") { return true };
        if todo!("translate IsExpression at Kotlin line 292") { return false };
        return equal_to(other);
    }

    fn equal_to(&self, other: KeyTree, memo: Option<PairMemo<bool>>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 300") { return true };
        if hash_code() != other.hash_code() { return false };
        let pairs = memo.unwrap_or_else(|| PairMemo::new());
        return pairs.todo!("translate CallExpression at Kotlin line 303");
    }

    pub fn hash_code(&self) -> i32 { self.cached_hash_code.unwrap_or_else(|| self.by_type.hash_code().todo!("translate CallExpression at Kotlin line 314")) }

    pub fn to_string(&self) -> String { self.by_type.entries.todo!("translate CallExpression at Kotlin line 329") }
}

pub struct KeyTree_PairMemo<T> {
    values: Inferred,
}

impl<T> KeyTree_PairMemo<T> {
    pub fn new() -> Self {
        Self { values: IdentityHashMap::new() }
    }

    pub fn get(&self, left: KeyTree, right: KeyTree, compute: Box<dyn Fn() -> T>) -> T { self.values.todo!("translate CallExpression at Kotlin line 324").get_or_put(right, compute) }
}

pub struct KeyTree_Companion {
    pub empty: KeyTree,
}

impl KeyTree_Companion {
    pub fn new() -> Self {
        Self { empty: KeyTree::new(HashMap::new()) }
    }

    fn snapshot_by_type(&self, by_type: HashMap<GraphQLObjectType, HashMap<Key, KeyTree>>) -> HashMap<GraphQLObjectType, HashMap<Key, KeyTree>> {
        let snapshot = LinkedHashMap::new();
        todo!("translate ForExpression at Kotlin line 345");
        return Collections::unmodifiable_map(snapshot);
    }
}

// Kotlin line 353
pub fn subtree_at(receiver: KeyTree, path: MatPath) -> KeyTree {
    let mut subtree = self;
    let mut parent_type = path.root_type;
    todo!("translate ForExpression at Kotlin line 357");
    return subtree;
}

// Kotlin line 364
pub trait KeyTreeFilter {
    fn invoke(&self, type_: GraphQLObjectType, key: Key, top_level: bool) -> Result;
    fn and(&self, other: KeyTreeFilter) -> KeyTreeFilter { AndFilter::new(self, other) }
    fn or(&self, other: KeyTreeFilter) -> KeyTreeFilter { OrFilter::new(self, other) }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyTreeFilter_Result {
    DROP,
    KEEP_WITHOUT_CHILDREN,
    KEEP_AND_RECURSE
}

pub struct KeyTreeFilter_Const {
    pub value: Result,
}

impl KeyTreeFilter_Const {
    pub fn new(value: Result) -> Self {
        Self { value }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, key: Key, top_level: bool) -> Result { self.value }
}

pub struct KeyTreeFilter_AndFilter {
    pub left: KeyTreeFilter,
    pub right: KeyTreeFilter,
}

impl KeyTreeFilter_AndFilter {
    pub fn new(left: KeyTreeFilter, right: KeyTreeFilter) -> Self {
        Self { left, right }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, key: Key, top_level: bool) -> Result { todo!("translate WhenExpression at Kotlin line 399") }
}

pub struct KeyTreeFilter_OrFilter {
    pub left: KeyTreeFilter,
    pub right: KeyTreeFilter,
}

impl KeyTreeFilter_OrFilter {
    pub fn new(left: KeyTreeFilter, right: KeyTreeFilter) -> Self {
        Self { left, right }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, key: Key, top_level: bool) -> Result { todo!("translate WhenExpression at Kotlin line 413") }
}

pub struct KeyTreeFilter_Companion {
    pub keep_all: KeyTreeFilter,
    pub drop_all: KeyTreeFilter,
}

impl KeyTreeFilter_Companion {
    pub fn new() -> Self {
        Self { keep_all: Const::new(KEEP_AND_RECURSE), drop_all: Const::new(DROP) }
    }
}
