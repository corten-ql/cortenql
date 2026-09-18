// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/mocks/MockRequiredSelectionSetRegistryTest.kt
use std::collections::{HashMap, HashSet};
use crate::selection_set_variable::FromObjectFieldVariable;
use crate::required_selection_set::RequiredSelectionSet;
use crate::variables_resolver::VariablesResolver;
use crate::selections_parser::SelectionsParser;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 12
pub struct MockRequiredSelectionSetRegistryTest {

}

impl MockRequiredSelectionSetRegistryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        let reg = MockRequiredSelectionSetRegistry::empty;
        let no_entries = vec![];
        assert_eq!(no_entries, reg.get_required_selection_sets_for_field("Foo".to_owned(), "x".to_owned()));
        assert_eq!(no_entries, reg.get_field_resolver_required_selection_sets("Foo".to_owned(), "y".to_owned()));
        assert_eq!(no_entries, reg.get_required_selection_sets_for_type("Foo".to_owned()));
    }

    pub fn field_resolver_entry(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 25"), "x".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 26"), "x y".to_owned())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 27"), "x".to_owned())::build();
        assert_required_selection_set_list_equals(vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false)], reg.get_required_selection_sets_for_field("Foo".to_owned(), "f1".to_owned()));
        assert_required_selection_set_list_equals(vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x y".to_owned()), vec![], false)], reg.get_required_selection_sets_for_field("Foo".to_owned(), "f2".to_owned()));
        assert_required_selection_set_list_equals(vec![RequiredSelectionSet::new(SelectionsParser::parse("Bar".to_owned(), "x".to_owned()), vec![], false)], reg.get_required_selection_sets_for_field("Bar".to_owned(), "b1".to_owned()));
    }

    pub fn field_resolver_entry_with_variables(&self) {
        let variable_resolver = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Foo".to_owned(), "b".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("a".to_owned(), "b".to_owned())], false);
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 73"), format!("x(arg:\{}), b", a), variable_resolver)::build();
        let rss_with_variable = RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), format!("x(arg:\{}), b", a)), variable_resolver, false);
        assert_required_selection_set_list_equals(vec![rss_with_variable], reg.get_required_selection_sets_for_field("Foo".to_owned(), "f2".to_owned()));
    }

    pub fn type_checker_entry(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Bar".to_owned(), "x".to_owned())::build();
        assert_required_selection_set_list_equals(vec![RequiredSelectionSet::new(SelectionsParser::parse("Bar".to_owned(), "x".to_owned()), vec![], true)], reg.get_required_selection_sets_for_type("Bar".to_owned()));
    }

    pub fn type_checker_entry_with_variables(&self) {
        let variable_resolver = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Foo".to_owned(), "b".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("a".to_owned(), "b".to_owned())], true);
        let reg = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("Foo".to_owned(), format!("x(arg:\{}), b", a), variable_resolver)::build();
        assert_required_selection_set_list_equals(vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), format!("x(arg:\{}), b", a)), variable_resolver, true)], reg.get_required_selection_sets_for_type("Foo".to_owned()));
    }

    pub fn field_resolver_entry_for_type(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 141"), "x".to_owned())::build();
        let rsss = reg.get_required_selection_sets_for_field("Foo".to_owned(), "f1".to_owned());
        assert_eq!(1, rsss.len());
        let rss = rsss.first();
        assert_eq!("Query".to_owned(), rss.selections.type_name);
    }

    pub fn plus(&self) {
        let a = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 155"), "x".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 156"), "y".to_owned())::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 157"), "y".to_owned())::type_checker_entry("Foo".to_owned(), "x".to_owned())::build();
        let b = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 161"), "y2".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 162"), "z".to_owned())::type_checker_entry("Foo".to_owned(), "z".to_owned())::build();
        let result = a + b;
        assert_required_selection_set_list_equals(vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], false)], result.get_required_selection_sets_for_field("Foo".to_owned(), "a".to_owned()));
        let result_for_b = result.get_required_selection_sets_for_field("Foo".to_owned(), "b".to_owned());
        let expected_for_b = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "y".to_owned()), vec![], true), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "y".to_owned()), vec![], false), RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "y2".to_owned()), vec![], false)];
        assert!(contains_all_rss(expected_for_b, result_for_b), "Result should contain all expected selection sets for field b".to_owned());
        assert_required_selection_set_list_equals(vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "z".to_owned()), vec![], true)], result.get_required_selection_sets_for_field("Foo".to_owned(), "c".to_owned()));
        let result_for_type = result.get_required_selection_sets_for_type("Foo".to_owned());
        let expected_for_type = vec![RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "x".to_owned()), vec![], true), RequiredSelectionSet::new(SelectionsParser::parse("Foo".to_owned(), "z".to_owned()), vec![], true)];
        assert!(contains_all_rss(expected_for_type, result_for_type), "Result should contain all expected selection sets for type Foo".to_owned());
        assert_eq!(vec![], result.get_required_selection_sets_for_field("Missing".to_owned(), "a".to_owned()));
    }

    fn contains_all_rss(&self, expected: Vec<RequiredSelectionSet>, actual: Vec<RequiredSelectionSet>) -> bool {
        return expected.todo!("translate CallExpression at Kotlin line 234");
    }
}
