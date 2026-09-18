// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/NodeInterfaceIdConsistencyRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 13
pub struct NodeInterfaceIdConsistencyRuleTest {
    preamble: String,
}

impl NodeInterfaceIdConsistencyRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![NodeInterfaceIdConsistencyRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn should_fail_when_a_node_object_also_implements_a_non_node_interface_with_an_id_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 25").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 30");
        todo!("translate BinaryExpression at Kotlin line 31");
        todo!("translate BinaryExpression at Kotlin line 32");
        todo!("translate BinaryExpression at Kotlin line 33");
    }

    pub fn should_fail_when_a_node_interface_also_implements_a_non_node_interface_with_an_id_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 39").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 46");
        todo!("translate BinaryExpression at Kotlin line 47");
        todo!("translate BinaryExpression at Kotlin line 48");
        todo!("translate BinaryExpression at Kotlin line 49");
    }

    pub fn should_pass_when_the_co_implemented_interface_also_implements_node(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 55").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_pass_when_the_co_implemented_interface_has_no_id_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 66").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_pass_when_a_non_node_type_implements_an_interface_with_an_id_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 77").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_pass_for_a_node_type_with_no_other_implemented_interfaces(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 88").trim_indent());
        errors.should_be_empty();
    }

    pub fn should_report_one_error_per_non_node_interface_with_an_id_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 98").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 104");
        todo!("translate BinaryExpression at Kotlin line 105");
    }
}
