// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/FieldArgumentsRequireResolverRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct FieldArgumentsRequireResolverRuleTest {
    preamble: String,
}

impl FieldArgumentsRequireResolverRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![FieldArgumentsRequireResolverRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn valid_object_field_with_arguments_has_field_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 27").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_object_field_without_arguments_does_not_need_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 40").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_object_field_with_arguments_is_missing_field_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 53").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 60");
        todo!("translate BinaryExpression at Kotlin line 61");
        todo!("translate BinaryExpression at Kotlin line 62");
        todo!("translate BinaryExpression at Kotlin line 63");
    }

    pub fn invalid_object_resolver_does_not_satisfy_argument_field_resolver_requirement(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 69").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 80");
        todo!("translate BinaryExpression at Kotlin line 81");
        todo!("translate BinaryExpression at Kotlin line 82");
    }

    pub fn invalid_every_argument_field_missing_resolver_is_reported(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 88").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 101");
        todo!("translate BinaryExpression at Kotlin line 102");
        todo!("translate BinaryExpression at Kotlin line 107");
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
    }

    pub fn valid_namespace_fields_with_arguments_are_handled_by_namespace_validation(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 115").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_regular_fields_inside_namespace_types_still_need_resolver_when_they_have_arguments(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 132").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 143");
        todo!("translate BinaryExpression at Kotlin line 144");
        todo!("translate BinaryExpression at Kotlin line 145");
    }
}
