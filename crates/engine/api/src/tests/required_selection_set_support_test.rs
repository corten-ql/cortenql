// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/bootstrap/executionregistry/RequiredSelectionSetSupportTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ProviderVariablesAPIData;
use vd_shared_bootstrap::execution_registry::SelectionsBlockConfig;
use vd_shared_bootstrap::execution_registry::VariableProviderEntryConfig;
use crate::execution_attribution::ExecutionAttribution;
use crate::selection_set_variable::FromArgumentVariable;
use crate::selection_set_variable::FromObjectFieldVariable;
use crate::selection_set_variable::FromQueryFieldVariable;
use crate::required_selection_sets::RequiredSelectionSets;
use crate::selections_parser::SelectionsParser;
use crate::variables_resolver::variable_names;

// Kotlin line 19
pub struct RequiredSelectionSetSupportTest {

}

impl RequiredSelectionSetSupportTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn assembly_with_no_selections_is_empty_even_when_variables_are_declared(&self) {
        let result = RequiredSelectionSetSupport::build_required_selection_sets(RequiredSelectionSetSupport::AssemblyInput::new(None, None, vec![FromArgumentVariable::new("unused".to_owned(), "arg".to_owned())], vec![], None));
        assert_eq!(RequiredSelectionSets::empty(), result);
    }

    pub fn assembly_recognizes_a_variable_referenced_by_a_named_fragment(&self) {
        let selections = SelectionsParser::parse("Query".to_owned(), "fragment Main on Query { ...Part } fragment Part on Query { ...Nested } ".to_owned() + format!("fragment Nested on Query { foo(x: \{}) } fragment Unused on Query { foo(x: \{}) }", used, ignored));
        let attribution = ExecutionAttribution::from_resolver("ExampleResolver".to_owned());
        let result = RequiredSelectionSetSupport::build_required_selection_sets(RequiredSelectionSetSupport::AssemblyInput::new(selections, None, vec![FromArgumentVariable::new("used".to_owned(), "arg".to_owned())], vec![], attribution));
        assert_eq!(set_of("used".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 54"));
        assert_eq!(attribution, todo!("translate SafeQualifiedExpression at Kotlin line 55"));
    }

    pub fn assembly_retains_attribution_on_field_variable_dependencies(&self) {
        let selections = SelectionsParser::parse("Query".to_owned(), format!("foo(x: \{}) baz", from_field));
        let attribution = ExecutionAttribution::from_resolver("ExampleResolver".to_owned());
        let result = RequiredSelectionSetSupport::build_required_selection_sets(RequiredSelectionSetSupport::AssemblyInput::new(selections, None, vec![FromObjectFieldVariable::new("fromField".to_owned(), "baz".to_owned())], vec![], attribution));
        assert_eq!(attribution, todo!("translate SafeQualifiedExpression at Kotlin line 73"));
        assert_eq!(ExecutionAttribution::from_variables_resolver("RESOLVER:ExampleResolver".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 76"));
    }

    pub fn to_selection_set_variable_from_argument_maps_to_from_argument_variable_preserving_name_and_path(&self) {
        let result = RequiredSelectionSetSupport::to_selection_set_variable(ProviderVariablesAPIData::new("fromArgument".to_owned(), "argPath".to_owned()), "argVar".to_owned());
        assert_eq!(FromArgumentVariable::new("argVar".to_owned(), "argPath".to_owned()), result);
    }

    pub fn to_selection_set_variable_from_object_field_maps_to_from_object_field_variable_preserving_name_and_path(&self) {
        let result = RequiredSelectionSetSupport::to_selection_set_variable(ProviderVariablesAPIData::new("fromObjectField".to_owned(), "objField".to_owned()), "objVar".to_owned());
        assert_eq!(FromObjectFieldVariable::new("objVar".to_owned(), "objField".to_owned()), result);
    }

    pub fn to_selection_set_variable_from_query_field_maps_to_from_query_field_variable_preserving_name_and_path(&self) {
        let result = RequiredSelectionSetSupport::to_selection_set_variable(ProviderVariablesAPIData::new("fromQueryField".to_owned(), "queryField".to_owned()), "queryVar".to_owned());
        assert_eq!(FromQueryFieldVariable::new("queryVar".to_owned(), "queryField".to_owned()), result);
    }

    pub fn to_selection_set_variable_unknown_type_throws_illegal_state_exception_naming_type_and_variable(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 113");
        assert_not_null(exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 120").contains("fromSomethingElse".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 121").contains("badVar".to_owned()));
    }

    pub fn build_selection_set_variables_both_blocks_null_yields_empty_list(&self) {
        assert_eq!(vec![], RequiredSelectionSetSupport::build_selection_set_variables(None, None));
    }

    pub fn build_selection_set_variables_block_with_empty_providers_yields_empty_list(&self) {
        let block = SelectionsBlockConfig::new("fragment _ on Query { foo }".to_owned(), vec![]);
        assert_eq!(vec![], RequiredSelectionSetSupport::build_selection_set_variables(block, None));
    }

    pub fn build_selection_set_variables_aggregates_providers_across_object_and_query_blocks(&self) {
        let object_block = SelectionsBlockConfig::new("fragment _ on Query { obj }".to_owned(), vec![VariableProviderEntryConfig::new(map_of(todo!("translate BinaryExpression at Kotlin line 151")), ProviderVariablesAPIData::new("fromObjectField".to_owned(), "obj".to_owned()))]);
        let query_block = SelectionsBlockConfig::new("fragment _ on Query { query }".to_owned(), vec![VariableProviderEntryConfig::new(map_of(todo!("translate BinaryExpression at Kotlin line 160")), ProviderVariablesAPIData::new("fromQueryField".to_owned(), "query".to_owned()))]);
        let result = RequiredSelectionSetSupport::build_selection_set_variables(object_block, query_block);
        assert_eq!(vec![FromObjectFieldVariable::new("objVar".to_owned(), "obj".to_owned()), FromQueryFieldVariable::new("queryVar".to_owned(), "query".to_owned())], result);
    }

    pub fn build_selection_set_variables_single_provider_entry_with_multiple_provided_variables_keys_expands_to_one_variable_per_key(&self) {
        let block = SelectionsBlockConfig::new("fragment _ on Query { arg }".to_owned(), vec![VariableProviderEntryConfig::new(linked_map_of(todo!("translate BinaryExpression at Kotlin line 190"), todo!("translate BinaryExpression at Kotlin line 190")), ProviderVariablesAPIData::new("fromArgument".to_owned(), "arg".to_owned()))]);
        let result = RequiredSelectionSetSupport::build_selection_set_variables(block, None);
        assert_eq!(vec![FromArgumentVariable::new("a".to_owned(), "arg".to_owned()), FromArgumentVariable::new("b".to_owned(), "arg".to_owned())], result);
    }

    pub fn parse_variable_type_entries_parses_name_and_type_and_trims_surrounding_whitespace(&self) {
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 217"), todo!("translate BinaryExpression at Kotlin line 217")), RequiredSelectionSetSupport::parse_variable_type_entries(vec!["  a :  Int! ".to_owned(), "b: String".to_owned()]));
    }

    pub fn parse_variable_type_entries_ignores_blank_entries(&self) {
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 225")), RequiredSelectionSetSupport::parse_variable_type_entries(vec!["".to_owned(), "   ".to_owned(), "\t".to_owned(), "a: Int!".to_owned()]));
    }

    pub fn parse_variable_type_entries_empty_input_yields_empty_map(&self) {
        assert_eq!(HashMap::new(), RequiredSelectionSetSupport::parse_variable_type_entries(vec![]));
    }

    pub fn parse_variable_type_entries_missing_colon_throws_illegal_argument_exception(&self) {
        todo!("translate CallExpression at Kotlin line 240");
    }

    pub fn parse_variable_type_entries_empty_name_throws_illegal_argument_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 247");
        assert_not_null(exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 251").contains("name is empty".to_owned()));
    }

    pub fn parse_variable_type_entries_empty_type_throws_illegal_argument_exception(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 256");
        assert_not_null(exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 260").contains("type is empty".to_owned()));
    }
}
