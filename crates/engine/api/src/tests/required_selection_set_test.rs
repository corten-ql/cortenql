// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/RequiredSelectionSetTest.kt
use std::collections::{HashMap, HashSet};
use crate::selections_parser::SelectionsParser;

// Kotlin line 10
pub struct RequiredSelectionSetTest {

}

impl RequiredSelectionSetTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn does_not_throw_when_created_with_no_variables(&self) {
        todo!("translate CallExpression at Kotlin line 13");
    }

    pub fn does_not_throw_when_all_variables_are_bound(&self) {
        todo!("translate CallExpression at Kotlin line 24");
    }

    pub fn throws_when_created_with_unbound_variables(&self) {
        todo!("translate CallExpression at Kotlin line 37");
    }

    pub fn throws_when_a_reachable_named_fragment_contains_an_unbound_variable(&self) {
        let selections = SelectionsParser::parse("Query".to_owned(), "fragment Main on Query { ...Part } fragment Part on Query { ...Nested } ".to_owned() + format!("fragment Nested on Query { x(y: \{}) }", missing));
        let exception = todo!("translate CallExpression at Kotlin line 54");
        assert!(exception.message.contains("missing".to_owned()));
    }

    pub fn accepts_bound_named_fragment_variables_and_ignores_unreachable_fragment_references(&self) {
        let selections = SelectionsParser::parse("Query".to_owned(), "fragment Main on Query { ...Part } fragment Part on Query { ...Nested } ".to_owned() + format!("fragment Nested on Query { x(y: \{}) } fragment Unused on Query { x(y: \{}) }", bound, ignored));
        todo!("translate CallExpression at Kotlin line 69");
    }

    pub fn distinct_instances_receive_distinct_ids(&self) {
        let rss1 = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "x".to_owned()), vec![], false);
        let rss2 = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "x".to_owned()), vec![], false);
        assert_not_same(rss1.id, rss2.id);
    }
}
