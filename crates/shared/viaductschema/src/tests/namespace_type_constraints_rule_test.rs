// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/NamespaceTypeConstraintsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct NamespaceTypeConstraintsRuleTest {
    preamble: String,
}

impl NamespaceTypeConstraintsRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent() }
    }

    fn validate(&self, sdl: String, rule: NamespaceTypeConstraintsRule) -> Inferred { SchemaValidator::new(vec![vec![rule]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn valid_no_errors(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 30").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_nested_namespace_types(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 45").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_field_returning_namespace_type_has_arguments(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 65");
        todo!("translate BinaryExpression at Kotlin line 66");
        todo!("translate BinaryExpression at Kotlin line 67");
        todo!("translate BinaryExpression at Kotlin line 68");
    }

    pub fn invalid_field_returning_namespace_type_is_a_list(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 74").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 81");
        todo!("translate BinaryExpression at Kotlin line 82");
        todo!("translate BinaryExpression at Kotlin line 83");
        todo!("translate BinaryExpression at Kotlin line 84");
    }

    pub fn invalid_namespace_type_is_a_union_member(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 90").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 98");
        todo!("translate BinaryExpression at Kotlin line 99");
        let in_union_error = errors.todo!("translate CallExpression at Kotlin line 103");
        todo!("translate BinaryExpression at Kotlin line 104");
        todo!("translate BinaryExpression at Kotlin line 105");
    }

    pub fn invalid_namespace_type_is_never_used_as_a_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 111").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 118");
        todo!("translate BinaryExpression at Kotlin line 119");
        todo!("translate BinaryExpression at Kotlin line 120");
    }

    pub fn invalid_namespace_type_is_returned_by_two_fields_on_the_same_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 126").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 133");
        todo!("translate BinaryExpression at Kotlin line 134");
        todo!("translate BinaryExpression at Kotlin line 135");
        todo!("translate BinaryExpression at Kotlin line 136");
        todo!("translate BinaryExpression at Kotlin line 137");
    }

    pub fn invalid_namespace_type_is_returned_from_fields_on_different_valid_parent_types(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 143").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 150");
        todo!("translate BinaryExpression at Kotlin line 151");
        todo!("translate BinaryExpression at Kotlin line 152");
    }

    pub fn invalid_namespace_type_returned_by_non_root_non_namespace_parent(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 158").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 165");
        todo!("translate BinaryExpression at Kotlin line 166");
        todo!("translate BinaryExpression at Kotlin line 167");
        todo!("translate BinaryExpression at Kotlin line 168");
    }

    pub fn invalid_namespace_type_field_is_non_null(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 174").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 181");
        todo!("translate BinaryExpression at Kotlin line 182");
        todo!("translate BinaryExpression at Kotlin line 183");
        todo!("translate BinaryExpression at Kotlin line 184");
    }

    pub fn valid_namespace_type_under_mutation_root(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 190").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_nested_namespace_types_under_mutation_root(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 203").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_namespace_type_returned_by_non_root_non_namespace_parent_still_fails_with_mutation_present(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 217").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 225");
        todo!("translate BinaryExpression at Kotlin line 226");
        todo!("translate BinaryExpression at Kotlin line 227");
    }

    pub fn invalid_namespace_type_returned_from_both_query_and_mutation_roots(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 233").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 240");
        todo!("translate BinaryExpression at Kotlin line 241");
        todo!("translate BinaryExpression at Kotlin line 242");
    }

    pub fn multiple_violations_are_reported(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 248").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 255");
        todo!("translate BinaryExpression at Kotlin line 256");
    }

    pub fn invalid_field_returning_namespace_type_carries_resolver(&self) {
        let resolver_name = NamespaceTypeConstraintsRule::new()::conflicting_field_directives::single();
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 266").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 276");
        todo!("translate BinaryExpression at Kotlin line 277");
        todo!("translate BinaryExpression at Kotlin line 278");
    }

    pub fn valid_directive_not_in_default_conflicting_set_is_allowed(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 285").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_custom_configured_directive_is_properly_rejected(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 302").trim_indent(), NamespaceTypeConstraintsRule::new(set_of("customResolver".to_owned())));
        todo!("translate BinaryExpression at Kotlin line 316");
        todo!("translate BinaryExpression at Kotlin line 317");
        todo!("translate BinaryExpression at Kotlin line 318");
    }

    pub fn invalid_namespace_type_is_also_a_connection_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 324").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 331");
        todo!("translate BinaryExpression at Kotlin line 332");
        todo!("translate BinaryExpression at Kotlin line 333");
        todo!("translate BinaryExpression at Kotlin line 334");
        todo!("translate BinaryExpression at Kotlin line 335");
    }

    pub fn invalid_namespace_type_is_also_an_edge_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 341").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 348");
        todo!("translate BinaryExpression at Kotlin line 349");
        todo!("translate BinaryExpression at Kotlin line 350");
        todo!("translate BinaryExpression at Kotlin line 351");
    }

    pub fn valid_namespace_type_may_contain_a_field_returning_a_connection_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 357").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_field_with_multiple_conflicting_directives_reports_single_error(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 370").trim_indent(), NamespaceTypeConstraintsRule::new(set_of("fakeA".to_owned(), "fakeB".to_owned())));
        todo!("translate BinaryExpression at Kotlin line 385");
        todo!("translate BinaryExpression at Kotlin line 386");
        todo!("translate BinaryExpression at Kotlin line 387");
        todo!("translate BinaryExpression at Kotlin line 388");
    }
}
