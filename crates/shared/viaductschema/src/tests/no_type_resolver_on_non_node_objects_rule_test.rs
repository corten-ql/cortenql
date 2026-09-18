// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/NoTypeResolverOnNonNodeObjectsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct NoTypeResolverOnNonNodeObjectsRuleTest {
    preamble: String,
}

impl NoTypeResolverOnNonNodeObjectsRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![NoTypeResolverOnNonNodeObjectsRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn valid_node_type_may_declare_type_level_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 30").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_non_node_object_may_declare_field_level_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 48").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_non_node_object_cannot_declare_type_level_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 65").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 76");
        todo!("translate BinaryExpression at Kotlin line 77");
        todo!("translate BinaryExpression at Kotlin line 78");
        todo!("translate BinaryExpression at Kotlin line 79");
        todo!("translate BinaryExpression at Kotlin line 80");
    }

    pub fn invalid_extended_type_cannot_declare_type_level_resolver_without_node(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 86").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 99");
        todo!("translate BinaryExpression at Kotlin line 100");
        todo!("translate BinaryExpression at Kotlin line 101");
    }

    pub fn invalid_error_location_points_to_the_extension_file_not_the_base_type_file(&self) {
        let base_url = todo!("translate PostfixExpression at Kotlin line 106");
        let extension_url = todo!("translate PostfixExpression at Kotlin line 107");
        let schema = ViaductSchema::from_type_definition_registry(vec![base_url, extension_url]);
        let errors = SchemaValidator::new(vec![vec![NoTypeResolverOnNonNodeObjectsRule::new()]])::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 112");
        todo!("translate BinaryExpression at Kotlin line 113");
    }
}
