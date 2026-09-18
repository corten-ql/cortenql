// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/PageInfoLocationRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 13
pub struct PageInfoLocationRuleTest {

}

impl PageInfoLocationRuleTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn rule(&self) -> Inferred { PageInfoLocationRule::new("partition/".to_owned()) }

    fn validate_inline(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![rule()]])::validate(ViaductSchema::from_type_definition_registry(sdl)) }

    fn validate_files(&self, resource_paths: String) -> Inferred { SchemaValidator::new(vec![vec![rule()]])::validate(ViaductSchema::from_type_definition_registry(resource_paths.todo!("translate CallExpression at Kotlin line 23"))) }

    pub fn valid_page_info_defined_in_schemabase_no_partition_path(&self) {
        let errors = validate_inline(todo!("translate StringTemplateExpression at Kotlin line 30").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_page_info_absent_viaduct_auto_generates_it(&self) {
        let errors = validate_inline("type Query { hello: String }".to_owned());
        errors.should_be_empty();
    }

    pub fn invalid_page_info_defined_inside_a_module_partition(&self) {
        let errors = validate_files("/validation/application/query.graphql".to_owned(), "/validation/partition/testmodule/graphql/page_info.graphql".to_owned());
        todo!("translate BinaryExpression at Kotlin line 55");
        todo!("translate BinaryExpression at Kotlin line 56");
        todo!("translate BinaryExpression at Kotlin line 57");
        todo!("translate BinaryExpression at Kotlin line 58");
    }
}
