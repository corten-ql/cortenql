// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/CrossModuleExtensionFieldsResolverRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 13
pub struct CrossModuleExtensionFieldsResolverRuleTest {

}

impl CrossModuleExtensionFieldsResolverRuleTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn rule(&self) -> Inferred { CrossModuleExtensionFieldsResolverRule::new("partition/".to_owned()) }

    fn validate(&self, resource_paths: String) -> Inferred { SchemaValidator::new(vec![vec![rule()]])::validate(ViaductSchema::from_type_definition_registry(resource_paths.todo!("translate CallExpression at Kotlin line 19"))) }

    pub fn valid_cross_module_extension_fields_all_have_resolver(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/object_types.graphql".to_owned(), "/validation/partition/moduleb/graphql/object_extensions_with_resolvers.graphql".to_owned());
        errors.should_be_empty();
    }

    pub fn valid_same_module_extension_fields_without_resolver_are_allowed(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/object_types.graphql".to_owned(), "/validation/partition/modulea/graphql/object_same_module_extension.graphql".to_owned());
        errors.should_be_empty();
    }

    pub fn valid_application_level_extension_fields_without_resolver_are_allowed(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 45").trim_indent();
        let errors = SchemaValidator::new(vec![vec![rule()]])::validate(ViaductSchema::from_type_definition_registry(sdl));
        errors.should_be_empty();
    }

    pub fn invalid_cross_module_extension_field_missing_resolver(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/object_types.graphql".to_owned(), "/validation/partition/moduleb/graphql/object_extensions_missing_resolvers.graphql".to_owned());
        todo!("translate BinaryExpression at Kotlin line 63");
        todo!("translate BinaryExpression at Kotlin line 64");
        todo!("translate BinaryExpression at Kotlin line 65");
        todo!("translate BinaryExpression at Kotlin line 66");
        todo!("translate BinaryExpression at Kotlin line 67");
    }

    pub fn invalid_multiple_fields_in_cross_module_extension_missing_resolver_each_produce_an_error(&self) {
        let errors = validate("/validation/application/query.graphql".to_owned(), "/validation/partition/modulea/graphql/object_types.graphql".to_owned(), "/validation/partition/modulec/graphql/object_extensions_all_missing_resolvers.graphql".to_owned());
        todo!("translate BinaryExpression at Kotlin line 77");
        todo!("translate BinaryExpression at Kotlin line 78");
        todo!("translate BinaryExpression at Kotlin line 79");
        todo!("translate BinaryExpression at Kotlin line 80");
    }
}
