// Draft only. Source core/engine/runtime/src/jmh/kotlin/viaduct/engine/runtime/execution/IndexBenchmark.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 18
pub struct IndexBenchmark {

}

impl IndexBenchmark {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn find_in_single_index(&self, state: IndexState, blackhole: Blackhole) {
        blackhole.consume(state.single_index[state.single_lookup_key]);
    }

    pub fn find_in_thousand_item_index(&self, state: IndexState, blackhole: Blackhole) {
        blackhole.consume(state.thousand_item_index[state.thousand_item_lookup_key]);
    }

    pub fn find_in_thousand_plus_thousand_composite_index(&self, state: IndexState, blackhole: Blackhole) {
        blackhole.consume(state.composite_index[state.composite_lookup_key]);
    }

    pub fn merge_thousand_plus_thousand_indexes(&self, state: IndexState, blackhole: Blackhole) {
        blackhole.consume(state.merge_base_index.merge(state.merge_overrides_index));
    }
}

pub struct IndexBenchmark_IndexState {
    pub single_index: Index<Key, Value>,
    pub single_lookup_key: Key,
    pub thousand_item_index: Index<Key, Value>,
    pub thousand_item_lookup_key: Key,
    pub composite_index: Index<Key, Value>,
    pub composite_lookup_key: Key,
    pub merge_base_index: Index<Key, Value>,
    pub merge_overrides_index: Index<Key, Value>,
    thousand_item_count: i32,
}

impl IndexBenchmark_IndexState {
    pub fn new() -> Self {
        Self { single_index: todo!("derive property at Kotlin line 27"), single_lookup_key: todo!("derive property at Kotlin line 28"), thousand_item_index: todo!("derive property at Kotlin line 29"), thousand_item_lookup_key: todo!("derive property at Kotlin line 30"), composite_index: todo!("derive property at Kotlin line 31"), composite_lookup_key: todo!("derive property at Kotlin line 32"), merge_base_index: todo!("derive property at Kotlin line 33"), merge_overrides_index: todo!("derive property at Kotlin line 34"), thousand_item_count: 1000 }
    }

    pub fn setup(&self) {
        self.single_index = Index::single(Key::new(0), Value::new(0));
        self.single_lookup_key = Key::new(0);
        self.thousand_item_index = build_index(0, self.thousand_item_count);
        self.thousand_item_lookup_key = Key::new(self.thousand_item_count - 1);
        self.merge_base_index = build_index(0, self.thousand_item_count);
        self.merge_overrides_index = build_index(self.thousand_item_count, self.thousand_item_count);
        self.composite_index = self.merge_base_index.merge(self.merge_overrides_index);
        self.composite_lookup_key = Key::new(self.thousand_item_count + (self.thousand_item_count / 2));
        assert!(self.thousand_item_index[self.thousand_item_lookup_key] == Value::new(self.thousand_item_count - 1));
        assert!(self.composite_index[self.composite_lookup_key] == Value::new(self.thousand_item_count + (self.thousand_item_count / 2)));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexBenchmark_Key {
    pub id: i32,
}

impl IndexBenchmark_Key {
    pub fn new(id: i32) -> Self {
        Self { id }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexBenchmark_Value {
    pub id: i32,
}

impl IndexBenchmark_Value {
    pub fn new(id: i32) -> Self {
        Self { id }
    }
}

pub struct IndexBenchmark_Companion {

}

impl IndexBenchmark_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn build_index(&self, start: i32, count: i32) -> Index<Key, Value> {
        let builder = Index::builder();
        todo!("translate ForExpression at Kotlin line 98");
        return builder.build();
    }
}
