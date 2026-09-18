// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/RequiredSelectionSetsTest.kt
use std::collections::{HashMap, HashSet};
use crate::selections_parser::SelectionsParser;

// Kotlin line 9
pub struct RequiredSelectionSetsTest {

}

impl RequiredSelectionSetsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_returns_instance_with_null_object_selections_and_null_query_selections(&self) {
        let empty = RequiredSelectionSets::empty();
        assert_null(empty.object_selections);
        assert_null(empty.query_selections);
    }

    pub fn empty_returns_the_same_singleton_instance(&self) {
        assert_same(RequiredSelectionSets::empty(), RequiredSelectionSets::empty());
    }

    pub fn can_construct_with_non_null_selections(&self) {
        let object_selections = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "x".to_owned()), vec![], false);
        let query_selections = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "y".to_owned()), vec![], false);
        let rss = RequiredSelectionSets::new(object_selections, query_selections);
        assert_same(object_selections, rss.object_selections);
        assert_same(query_selections, rss.query_selections);
    }

    pub fn data_class_equality_works(&self) {
        let a = RequiredSelectionSets::new(None, None);
        let b = RequiredSelectionSets::new(None, None);
        assert_eq!(a, b);
    }
}
