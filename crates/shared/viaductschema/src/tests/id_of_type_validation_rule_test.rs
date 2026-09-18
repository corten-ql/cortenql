// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/IdOfTypeValidationRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 13
pub struct IdOfTypeValidationRuleTest {
    preamble: String,
}

impl IdOfTypeValidationRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![IdOfTypeValidationRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn should_pass_when_id_of_references_a_node_object(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 26").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_pass_when_id_of_references_a_node_interface(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 39").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_pass_when_id_of_references_node_directly(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 52").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_pass_when_id_of_is_on_a_field_argument(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 64").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_pass_when_id_of_is_on_an_input_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 77").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_fail_when_id_of_references_a_non_existent_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 91").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 97");
        todo!("translate BinaryExpression at Kotlin line 98");
        todo!("translate BinaryExpression at Kotlin line 99");
        todo!("translate BinaryExpression at Kotlin line 100");
    }

    pub fn should_fail_when_id_of_references_a_type_that_does_not_implement_node(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 106").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 113");
        todo!("translate BinaryExpression at Kotlin line 114");
        todo!("translate BinaryExpression at Kotlin line 115");
        todo!("translate BinaryExpression at Kotlin line 116");
    }

    pub fn should_fail_when_id_of_references_an_enum_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 122").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 129");
        todo!("translate BinaryExpression at Kotlin line 130");
        todo!("translate BinaryExpression at Kotlin line 131");
    }

    pub fn should_fail_when_id_of_on_argument_references_non_existent_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 137").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 143");
        todo!("translate BinaryExpression at Kotlin line 144");
        todo!("translate BinaryExpression at Kotlin line 145");
    }

    pub fn should_report_multiple_errors_for_multiple_invalid_fields(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 151").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 158");
        todo!("translate BinaryExpression at Kotlin line 159");
    }

    pub fn should_fail_when_id_of_on_input_field_references_non_existent_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 172");
        todo!("translate BinaryExpression at Kotlin line 173");
        todo!("translate BinaryExpression at Kotlin line 174");
        todo!("translate BinaryExpression at Kotlin line 175");
    }
}
