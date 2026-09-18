// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/SchemaExtensionsValidatorTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 12
pub struct SchemaExtensionsValidatorTest {

}

impl SchemaExtensionsValidatorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_extensions_only_schema_passes_validation(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 16").trim_indent());
        let errors = SchemaExtensionsValidator::validate(schema);
        errors.should_be_empty();
    }

    pub fn page_info_defined_in_schemabase_is_not_an_error(&self) {
        let schema = ViaductSchema::from_type_definition_registry(vec![todo!("translate PostfixExpression at Kotlin line 33")]);
        let errors = SchemaExtensionsValidator::validate(schema);
        errors.should_be_empty();
    }

    pub fn custom_scalar_and_subscription_are_still_flagged(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 44").trim_indent());
        let errors = SchemaExtensionsValidator::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 57");
        todo!("translate BinaryExpression at Kotlin line 58");
    }

    pub fn no_cross_module_input_extensions_rule_is_not_applied_in_extensions_mode(&self) {
        let schemabase_url = todo!("translate PostfixExpression at Kotlin line 66");
        let schema = ViaductSchema::from_type_definition_registry(vec![schemabase_url]);
        let errors = SchemaExtensionsValidator::validate(schema);
        errors.should_be_empty();
    }

    pub fn application_only_definitions_rule_is_not_applied_in_extensions_mode(&self) {
        let module_directive_url = todo!("translate PostfixExpression at Kotlin line 76");
        let schema = ViaductSchema::from_type_definition_registry(vec![module_directive_url]);
        let errors = SchemaExtensionsValidator::validate(schema);
        errors.should_be_empty();
    }

    pub fn node_interface_id_consistency_rule_is_applied_in_extensions_mode(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 88").trim_indent());
        let errors = SchemaExtensionsValidator::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 99");
        todo!("translate BinaryExpression at Kotlin line 100");
    }
}
