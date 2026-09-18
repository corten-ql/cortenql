// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/spi/NodeResolverExecutorTest.kt
use std::collections::{HashMap, HashSet};
use crate::engine_selection_set::EngineSelectionSet;

// Kotlin line 9
pub struct NodeResolverExecutorTest {

}

impl NodeResolverExecutorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_selectors_support_hash_lookups_without_hashing_selections(&self) {
        let first = NodeResolverExecutor::Selector::new("first".to_owned(), UnhashableSelections::new("id".to_owned()));
        let second = NodeResolverExecutor::Selector::new("second".to_owned(), UnhashableSelections::new("id".to_owned()));
        let results = hash_map_of(todo!("translate BinaryExpression at Kotlin line 14"), todo!("translate BinaryExpression at Kotlin line 14"));
        assert_eq!("first result".to_owned(), results[NodeResolverExecutor::Selector::new("first".to_owned(), UnhashableSelections::new("id".to_owned()))]);
        assert_eq!("second result".to_owned(), results[second]);
    }

    pub fn different_selections_remain_distinct_despite_hash_collisions(&self) {
        let first = NodeResolverExecutor::Selector::new("node".to_owned(), UnhashableSelections::new("id".to_owned()));
        let second = NodeResolverExecutor::Selector::new("node".to_owned(), UnhashableSelections::new("name".to_owned()));
        let results = hash_map_of(todo!("translate BinaryExpression at Kotlin line 24"), todo!("translate BinaryExpression at Kotlin line 24"));
        assert_not_equals(first, second);
        assert_eq!(first.hash_code(), second.hash_code());
        assert_eq!(2, results.len());
        assert_eq!("first result".to_owned(), results[first]);
        assert_eq!("second result".to_owned(), results[second]);
    }
}

pub struct NodeResolverExecutorTest_UnhashableSelections {
    fields: String,
}

impl NodeResolverExecutorTest_UnhashableSelections {
    pub fn new(fields: String) -> Self {
        Self { fields }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate IsExpression at Kotlin line 34") && self.fields == other.fields }

    pub fn hash_code(&self) -> i32 { error("Selection trees must not be hashed when indexing node selectors".to_owned()) }
}
