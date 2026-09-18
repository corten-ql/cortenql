// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/ApplicationOnlyDefinitionsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct ApplicationOnlyDefinitionsRuleTest {

}

impl ApplicationOnlyDefinitionsRuleTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn rule(&self, module_path_pattern: String) -> Inferred { ApplicationOnlyDefinitionsRule::new(module_path_pattern) }

    pub fn should_pass_when_directive_is_defined_at_application_level(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 19").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let validator = SchemaValidator::new(vec![vec![rule()]]);
        let errors = validator.validate(schema);
        errors.should_be_empty();
    }

    pub fn should_pass_when_using_built_in_scalars(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 33").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let validator = SchemaValidator::new(vec![vec![rule()]]);
        let errors = validator.validate(schema);
        errors.should_be_empty();
    }

    pub fn should_fail_when_directive_is_defined_in_module_partition(&self) {
        let module_directive_url = todo!("translate PostfixExpression at Kotlin line 52");
        let query_url = todo!("translate PostfixExpression at Kotlin line 53");
        let schema = ViaductSchema::from_type_definition_registry(vec![query_url, module_directive_url]);
        let validator = SchemaValidator::new(vec![vec![rule()]]);
        let errors = validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 59");
        todo!("translate BinaryExpression at Kotlin line 60");
        todo!("translate BinaryExpression at Kotlin line 61");
        todo!("translate BinaryExpression at Kotlin line 62");
    }

    pub fn should_fail_when_scalar_is_defined_in_module_partition(&self) {
        let module_scalar_url = todo!("translate PostfixExpression at Kotlin line 67");
        let query_url = todo!("translate PostfixExpression at Kotlin line 68");
        let schema = ViaductSchema::from_type_definition_registry(vec![query_url, module_scalar_url]);
        let validator = SchemaValidator::new(vec![vec![rule()]]);
        let errors = validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 74");
        todo!("translate BinaryExpression at Kotlin line 75");
        todo!("translate BinaryExpression at Kotlin line 76");
        todo!("translate BinaryExpression at Kotlin line 77");
    }

    pub fn should_use_custom_module_path_pattern_when_provided(&self) {
        let module_directive_url = todo!("translate PostfixExpression at Kotlin line 82");
        let query_url = todo!("translate PostfixExpression at Kotlin line 83");
        let schema = ViaductSchema::from_type_definition_registry(vec![query_url, module_directive_url]);
        let validator = SchemaValidator::new(vec![vec![rule("non-matching-pattern/".to_owned())]]);
        let errors = validator.validate(schema);
        errors.should_be_empty();
    }
}
