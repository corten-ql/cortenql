// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/mocks/RequiredSelectionSetTestUtilsTest.kt
use std::collections::{HashMap, HashSet};
use crate::selection_set_variable::FromObjectFieldVariable;
use crate::required_selection_set::RequiredSelectionSet;
use crate::variables_resolver::VariablesResolver;
use crate::selections_parser::SelectionsParser;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 12
pub struct RequiredSelectionSetTestUtilsTest {

}

impl RequiredSelectionSetTestUtilsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn is_equal_to_returns_true_for_identical_selections_and_properties(&self) {
        let rss1 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x y".to_owned()), vec![], false);
        let rss2 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x y".to_owned()), vec![], false);
        assert(rss1.is_equal_to(rss2));
        assert(rss2.is_equal_to(rss1));
        todo!("translate CallExpression at Kotlin line 28");
    }

    pub fn returns_false_and_throws_for_different_selections(&self) {
        let rss1 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false);
        let rss2 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "y".to_owned()), vec![], false);
        assert(!rss1.is_equal_to(rss2));
        todo!("translate CallExpression at Kotlin line 47");
    }

    pub fn returns_false_and_throws_for_different_for_checker_flag(&self) {
        let rss1 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false);
        let rss2 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], true);
        assert(!rss1.is_equal_to(rss2));
        todo!("translate CallExpression at Kotlin line 66");
    }

    pub fn returns_false_and_throws_for_different_variables_resolvers(&self) {
        let variable_resolver = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Foo".to_owned(), "b".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("a".to_owned(), "b".to_owned())], false);
        let rss1 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false);
        let rss2 = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), variable_resolver, false);
        assert(!rss1.is_equal_to(rss2));
        todo!("translate CallExpression at Kotlin line 92");
    }

    pub fn returns_false_when_comparing_with_null(&self) {
        let rss = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false);
        assert(!rss.is_equal_to(None));
        todo!("translate CallExpression at Kotlin line 106");
    }

    pub fn assert_required_selection_set_equals_succeeds_when_both_are_null(&self) {
        todo!("translate CallExpression at Kotlin line 113");
    }

    pub fn assert_required_selection_set_equals_throws_when_expected_is_null_but_actual_is_not(&self) {
        let rss = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false);
        todo!("translate CallExpression at Kotlin line 126");
    }

    pub fn assert_required_selection_set_list_equals_succeeds_for_equal_lists(&self) {
        let list1 = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false), RequiredSelectionSet::new(SelectionsParser::parse("Bar".to_owned(), "y".to_owned()), vec![], true)];
        let list2 = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false), RequiredSelectionSet::new(SelectionsParser::parse("Bar".to_owned(), "y".to_owned()), vec![], true)];
        todo!("translate CallExpression at Kotlin line 142");
    }

    pub fn assert_required_selection_set_list_equals_throws_for_different_sized_lists(&self) {
        let list1 = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false)];
        let list2 = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false), RequiredSelectionSet::new(SelectionsParser::parse("Bar".to_owned(), "y".to_owned()), vec![], true)];
        let error = todo!("translate CallExpression at Kotlin line 157");
        assert(todo!("translate SafeQualifiedExpression at Kotlin line 160") == true);
    }

    pub fn assert_required_selection_set_list_equals_throws_for_lists_with_different_elements(&self) {
        let list1 = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false), RequiredSelectionSet::new(SelectionsParser::parse("Bar".to_owned(), "y".to_owned()), vec![], true)];
        let list2 = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false), RequiredSelectionSet::new(SelectionsParser::parse("Bar".to_owned(), "z".to_owned()), vec![], true)];
        let error = todo!("translate CallExpression at Kotlin line 174");
        assert(todo!("translate SafeQualifiedExpression at Kotlin line 177") == true);
    }

    pub fn assert_required_selection_set_list_equals_succeeds_for_empty_lists(&self) {
        todo!("translate CallExpression at Kotlin line 182");
    }
}
