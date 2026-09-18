// Draft only. Source core/tenant/ksp/src/test/kotlin/viaduct/ksp/validation/ValidateResolverVariablesTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct ValidateResolverVariablesTest {

}

impl ValidateResolverVariablesTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn variables_without_fragment_fails(&self) {
        let spec = make_spec(vec![make_variable("id".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 62"));
    }

    pub fn variables_with_object_value_fragment_passes(&self) {
        let spec = make_spec(vec![make_variable("id".to_owned())], vec![make_fragment(format!("fragment Main on TestType { id(x: \{}) }", test_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn variable_with_no_source_set_fails(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 82"));
    }

    pub fn variable_with_multiple_sources_fails(&self) {
        let spec = make_spec(vec![make_variable("id".to_owned(), "user.id".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 92"));
    }

    pub fn empty_from_object_field_path_fails(&self) {
        let spec = make_spec(vec![make_variable("".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 101"));
    }

    pub fn empty_from_query_field_path_fails(&self) {
        let spec = make_spec(vec![make_variable("".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 110"));
    }

    pub fn empty_from_argument_path_fails(&self) {
        let spec = make_spec(vec![make_variable("".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 119"));
    }

    pub fn duplicate_variable_names_across_annotations_fails(&self) {
        let spec = make_spec(vec![make_variable("viewerId".to_owned(), "id".to_owned()), make_variable("viewerId".to_owned(), "viewerId".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 131"));
    }

    pub fn duplicate_variable_name_between_annotation_and_provider_fails(&self) {
        let spec = make_spec(vec![make_variable("viewerId".to_owned(), "viewerId".to_owned())], vec![make_fragment(format!("fragment Main on TestType { name(x: \{}) }", viewer_id))], set_of("viewerId".to_owned()));
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 142"));
    }

    pub fn from_object_field_without_object_value_fragment_fails(&self) {
        let spec = make_spec(vec![make_variable("id".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 151"));
    }

    pub fn from_query_field_without_query_value_fragment_fails(&self) {
        let spec = make_spec(vec![make_variable("user.id".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 160"));
    }

    pub fn multiple_errors_reported_together(&self) {
        let spec = make_spec(vec![make_variable("var1".to_owned()), make_variable("var1".to_owned(), "".to_owned(), "path".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.len() > 1, todo!("translate StringTemplateExpression at Kotlin line 172"));
    }

    pub fn no_variables_produces_no_errors(&self) {
        let spec = make_spec(vec![]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn unused_variable_fails(&self) {
        let spec = make_spec(vec![make_variable("viewerId".to_owned(), "id".to_owned())], vec![make_fragment("fragment Main on TestType { id name }".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 190"));
    }

    pub fn used_variable_passes(&self) {
        let spec = make_spec(vec![make_variable("viewerId".to_owned(), "id".to_owned())], vec![make_fragment(format!("fragment Main on TestType { id name(viewerId: \{}) }", viewer_id))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn variable_used_in_nested_field_passes(&self) {
        let spec = make_spec(vec![make_variable("userId".to_owned(), "user".to_owned())], vec![make_fragment(format!("fragment Main on TestType { user { name(id: \{}) } }", user_id))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn variable_used_in_inline_fragment_passes(&self) {
        let spec = make_spec(vec![make_variable("viewerId".to_owned(), "viewerId".to_owned())], vec![make_fragment(format!("fragment Main on TestType { ... on TestType { name(viewerId: \{}) } }", viewer_id))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn variable_path_not_found_in_selections_fails(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "user.name".to_owned())], vec![make_fragment("fragment Main on TestType { id }".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 230"));
    }

    pub fn variable_path_found_in_selections_passes(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "user.name".to_owned())], vec![make_fragment(format!("fragment Main on TestType { user { name(x: \{}) } }", my_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn nested_path_resolves_correctly(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "a.b.c".to_owned())], vec![make_fragment(format!("fragment Main on TestType { a { b { c(x: \{}) } } }", my_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn partial_path_fails(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "a.b.c".to_owned())], vec![make_fragment(format!("fragment Main on TestType { a { b(x: \{}) } }", my_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 260"));
    }

    pub fn single_segment_path_works(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "id".to_owned())], vec![make_fragment(format!("fragment Main on TestType { id(x: \{}) name }", my_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn aliased_field_path_resolves_using_alias_name(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "myAlias.sub".to_owned())], vec![make_fragment(format!("fragment Main on TestType { myAlias: original { sub(x: \{}) } }", my_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn path_through_inline_fragment_resolves(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "name".to_owned())], vec![make_fragment(format!("fragment Main on TestType { ... on TestType { name(x: \{}) } }", my_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn path_through_named_fragment_spread_resolves(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "name".to_owned())], vec![make_fragment(format!("fragment Main on TestType { ...Details } fragment Details on TestType { name(x: \{}) }", my_var))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn path_inside_cross_leaf_fragment_spread_is_not_rejected(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "user.name".to_owned())], vec![make_fragment("fragment Main on TestType { ...UserFields }".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty(), format!("Cross-leaf spread should defer path validation, but got: {}", errors));
    }

    pub fn variable_used_only_inside_cross_leaf_fragment_spread_is_not_reported_unused(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "id".to_owned())], vec![make_fragment("fragment Main on TestType { id ...UserFields }".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty(), format!("Cross-leaf spread should defer unused-variable check, but got: {}", errors));
    }

    pub fn schema_free_checks_still_run_when_cross_leaf_spread_is_present(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned())], vec![make_fragment("fragment Main on TestType { id ...UserFields }".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 336"), format!("Expected source-count error, got: {}", errors));
    }

    pub fn from_query_field_path_resolved_against_query_fragment(&self) {
        let spec = make_spec(vec![make_variable("myVar".to_owned(), "viewer.name".to_owned())], vec![make_fragment(format!("fragment Main on Query { viewer { name(x: \{}) } }", my_var), ResolverFragmentType::query, "Query".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn used_variables_provider_var_passes(&self) {
        let spec = make_spec(vec![make_fragment(format!("fragment Main on TestType { name(x: \{}) }", provider_var))], set_of("providerVar".to_owned()));
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_empty());
    }

    pub fn unused_variables_provider_var_fails(&self) {
        let spec = make_spec(vec![make_fragment("fragment Main on TestType { name }".to_owned())], set_of("unusedVar".to_owned()));
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 366"));
    }

    pub fn multiple_unused_variables_reported(&self) {
        let spec = make_spec(vec![make_variable("varA".to_owned(), "a".to_owned()), make_variable("varB".to_owned(), "b".to_owned())], vec![make_fragment("fragment Main on TestType { id name }".to_owned())]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 379"));
    }

    pub fn unbound_variable_reference_fails(&self) {
        let spec = make_spec(vec![make_fragment(format!("fragment Main on TestType { name(viewerId: \{}) }", viewer_id))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.is_not_empty());
        assert!(errors.todo!("translate CallExpression at Kotlin line 389"));
    }

    pub fn variable_from_variables_provider_satisfies_reference(&self) {
        let spec = make_spec(vec![make_fragment(format!("fragment Main on TestType { name(viewerId: \{}) }", viewer_id))], set_of("viewerId".to_owned()));
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 399"));
    }

    pub fn mixed_sources_cover_all_references(&self) {
        let spec = make_spec(vec![make_variable("varA".to_owned(), "argA".to_owned())], vec![make_fragment(format!("fragment Main on TestType { name(a: \{}, b: \{}) }", var_a, var_b))], set_of("varB".to_owned()));
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 410"));
    }

    pub fn multiple_unbound_variables_reported(&self) {
        let spec = make_spec(vec![make_fragment(format!("fragment Main on TestType { name(a: \{}, b: \{}) }", a, b))]);
        let errors = ValidateResolverVariables::new(vec![spec])::validate();
        assert!(errors.todo!("translate CallExpression at Kotlin line 419"));
    }
}

pub struct ValidateResolverVariablesTest_Companion {

}

impl ValidateResolverVariablesTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn make_spec(&self, variables: Vec<ResolverVariableSpec>, fragments: Vec<ResolverFragmentSpec>, class_name: String, package_name: String, variables_provider_var_names: HashSet<String>) -> Inferred { ResolverAnnotationSpec::new(fragments, variables, Metadata::new(package_name, class_name, "Test.kt".to_owned(), "TestType".to_owned(), ResolverFragmentType::object), variables_provider_var_names) }

    fn make_variable(&self, name: String, from_object_field: Option<String>, from_query_field: Option<String>, from_argument: Option<String>) -> Inferred { ResolverVariableSpec::new(name, from_object_field, from_query_field, from_argument) }

    fn make_fragment(&self, fragment: String, fragment_type: ResolverFragmentType, type_name: String) -> Inferred { ResolverFragmentSpec::new(fragment, Metadata::new("com.example".to_owned(), "TestResolver".to_owned(), "Test.kt".to_owned(), type_name, fragment_type)) }
}
