// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/NoCrossModuleInputExtensionsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 12
pub struct NoCrossModuleInputExtensionsRuleTest {

}

impl NoCrossModuleInputExtensionsRuleTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn rule(&self) -> Inferred { NoCrossModuleInputExtensionsRule::new("partition/".to_owned()) }

    fn validate(&self, resource_paths: String) -> Inferred { SchemaValidator::new(vec![vec![rule()]])::validate(ViaductSchema::from_type_definition_registry(resource_paths.todo!("translate CallExpression at Kotlin line 18"))) }

    pub fn should_pass_when_enum_and_input_are_extended_within_the_same_module(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/types.graphql".to_owned(), "/validation/partition/modulea/graphql/extensions.graphql".to_owned());
        errors.should_be_empty();
    }

    pub fn should_pass_when_object_type_is_extended_across_modules(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 35").trim_indent();
        let errors = SchemaValidator::new(vec![vec![rule()]])::validate(ViaductSchema::from_type_definition_registry(sdl));
        errors.should_be_empty();
    }

    pub fn should_pass_when_enum_is_defined_and_extended_at_application_level_no_partition_path(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 47").trim_indent();
        let errors = SchemaValidator::new(vec![vec![rule()]])::validate(ViaductSchema::from_type_definition_registry(sdl));
        errors.should_be_empty();
    }

    pub fn should_fail_when_enum_is_extended_from_a_different_module(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/types.graphql".to_owned(), "/validation/partition/moduleb/graphql/extensions.graphql".to_owned());
        let enum_errors = errors.todo!("translate CallExpression at Kotlin line 66");
        todo!("translate BinaryExpression at Kotlin line 67");
        todo!("translate BinaryExpression at Kotlin line 68");
        todo!("translate BinaryExpression at Kotlin line 69");
        todo!("translate BinaryExpression at Kotlin line 70");
    }

    pub fn should_pass_when_application_level_schema_extends_a_module_defined_type(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/types.graphql".to_owned(), "/validation/application/extends_module_types.graphql".to_owned());
        errors.should_be_empty();
    }

    pub fn should_fail_when_input_is_extended_from_a_different_module(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/types.graphql".to_owned(), "/validation/partition/moduleb/graphql/extensions.graphql".to_owned());
        let input_errors = errors.todo!("translate CallExpression at Kotlin line 92");
        todo!("translate BinaryExpression at Kotlin line 93");
        todo!("translate BinaryExpression at Kotlin line 94");
        todo!("translate BinaryExpression at Kotlin line 95");
        todo!("translate BinaryExpression at Kotlin line 96");
    }

    pub fn should_fail_when_module_extends_schemabase_defined_enum_and_input_types(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/application/schemabase_types.graphql".to_owned(), "/validation/partition/modulea/graphql/extends_schemabase_types.graphql".to_owned());
        let appbase_errors = errors.todo!("translate CallExpression at Kotlin line 107");
        todo!("translate BinaryExpression at Kotlin line 108");
        let enum_errors = appbase_errors.todo!("translate CallExpression at Kotlin line 110");
        todo!("translate BinaryExpression at Kotlin line 111");
        todo!("translate BinaryExpression at Kotlin line 112");
        todo!("translate BinaryExpression at Kotlin line 113");
        todo!("translate BinaryExpression at Kotlin line 114");
        let input_errors = appbase_errors.todo!("translate CallExpression at Kotlin line 116");
        todo!("translate BinaryExpression at Kotlin line 117");
        todo!("translate BinaryExpression at Kotlin line 118");
        todo!("translate BinaryExpression at Kotlin line 119");
        todo!("translate BinaryExpression at Kotlin line 120");
    }
}
