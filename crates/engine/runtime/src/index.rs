// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/Index.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait Index<K, V> {
    fn find(&self, k: K) -> Option<V>;
    fn get(&self, k: K) -> Option<V> { find(k) }
    fn merge(&self, overrides: Index<K, V>) -> Index<K, V>;
    fn plus(&self, overrides: Index<K, V>) -> Index<K, V> { self.merge(overrides) }
}

pub struct Index_Companion {

}

impl Index_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty<K, V>(&self) -> Index<K, V> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 27") }

    pub fn builder<K, V>(&self) -> Builder<K, V> { Builder::new() }

    pub fn single<K, V>(&self, k: K, v: V) -> Index<K, V> { Single::new(k, v) }
}

pub struct Index_Builder<K, V> {
    index: Index<K, V>,
}

impl<K, V> Index_Builder<K, V> {
    pub fn new() -> Self {
        Self { index: empty() }
    }

    pub fn add(&self, overrides: Index<K, V>) -> Builder<K, V> {
        self.index = self.index.merge(overrides);
        return self;
    }

    pub fn add(&self, k: K, v: V) -> Builder<K, V> { add(Single::new(k, v)) }

    pub fn build(&self) -> Index<K, V> { self.index }
}

pub struct Index_Empty {

}

impl Index_Empty {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn find(&self, k: Option<KotlinAny>) -> Option<KotlinAny> { None }

    pub fn merge(&self, overrides: Index<Option<KotlinAny>, Option<KotlinAny>>) -> Index<Option<KotlinAny>, Option<KotlinAny>> { overrides }
}

pub struct Index_Single<K, V> {
    pub k: K,
    pub v: V,
}

impl<K, V> Index_Single<K, V> {
    pub fn new(k: K, v: V) -> Self {
        Self { k, v }
    }

    pub fn find(&self, k: K) -> Option<V> { if self.k == k {
        self.v;
    } else {
        None;
    } }

    pub fn merge(&self, overrides: Index<K, V>) -> Index<K, V> {
        return if todo!("translate BinaryExpression at Kotlin line 70") {
            self;
        } else {
            Composite::new(self, overrides);
        };
    }
}

pub struct Index_Composite<K, V> {
    base: Index<K, V>,
    overrides: Index<K, V>,
    flattened_map: Option<HashMap<K, V>>,
}

impl<K, V> Index_Composite<K, V> {
    pub fn new(base: Index<K, V>, overrides: Index<K, V>) -> Self {
        Self { base, overrides, flattened_map: None }
    }

    pub fn find(&self, k: K) -> Option<V> {
        let cached = self.flattened_map;
        if cached != None {
            return cached[k];
        };
        let map = todo!("translate CallExpression at Kotlin line 91");
        self.flattened_map = map;
        return map[k];
    }

    pub fn merge(&self, overrides: Index<K, V>) -> Index<K, V> {
        return if todo!("translate BinaryExpression at Kotlin line 100") {
            self;
        } else {
            Composite::new(self, overrides);
        };
    }

    fn put_entries(&self, index: Index<K, V>) {
        if todo!("translate BinaryExpression at Kotlin line 108") {
            return;
        };
        todo!("translate WhenExpression at Kotlin line 111");
    }
}
