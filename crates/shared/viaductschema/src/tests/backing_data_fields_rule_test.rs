// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/BackingDataFieldsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct BackingDataFieldsRuleTest {
    preamble: String,
}

impl BackingDataFieldsRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![BackingDataFieldsRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn should_pass_when_backing_data_field_has_backing_data_directive(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 27").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_fail_when_backing_data_field_on_object_type_is_missing_backing_data_directive(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 41").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 48");
        todo!("translate BinaryExpression at Kotlin line 49");
        todo!("translate BinaryExpression at Kotlin line 50");
        todo!("translate BinaryExpression at Kotlin line 51");
    }

    pub fn should_fail_when_backing_data_directive_is_used_without_backing_data_type_on_object_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 57").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 64");
        todo!("translate BinaryExpression at Kotlin line 65");
        todo!("translate BinaryExpression at Kotlin line 66");
        todo!("translate BinaryExpression at Kotlin line 67");
    }

    pub fn should_fail_for_both_directions_of_violation_on_object_type_extensions(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 73").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 82");
        todo!("translate BinaryExpression at Kotlin line 83");
        todo!("translate BinaryExpression at Kotlin line 87");
        todo!("translate BinaryExpression at Kotlin line 88");
    }

    pub fn should_reject_backing_data_type_and_directive_on_interface_fields(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 94").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 109");
        todo!("translate BinaryExpression at Kotlin line 110");
    }

    pub fn should_fail_when_backing_data_type_is_used_on_an_input_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 123").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 134");
        todo!("translate BinaryExpression at Kotlin line 135");
        todo!("translate BinaryExpression at Kotlin line 136");
        todo!("translate BinaryExpression at Kotlin line 137");
        todo!("translate BinaryExpression at Kotlin line 138");
        todo!("translate BinaryExpression at Kotlin line 139");
    }

    pub fn should_reject_backing_data_fields_inherited_from_interfaces(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 145").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 156");
    }

    pub fn should_pass_silently_when_backing_data_directive_is_used_on_input_field_without_backing_data_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent());
        errors.should_be_empty();
    }
}
