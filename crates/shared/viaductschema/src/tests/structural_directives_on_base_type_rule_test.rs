// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/StructuralDirectivesOnBaseTypeRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 13
pub struct StructuralDirectivesOnBaseTypeRuleTest {
    preamble: String,
}

impl StructuralDirectivesOnBaseTypeRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![StructuralDirectivesOnBaseTypeRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn valid_connection_on_base_type_definition(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 27").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_edge_on_base_type_definition(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 38").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_namespace_type_on_base_type_definition(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 49").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_extend_type_without_structural_directive_is_allowed(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 60").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_connection_on_extend_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 72").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 78");
        todo!("translate BinaryExpression at Kotlin line 79");
        todo!("translate BinaryExpression at Kotlin line 80");
        todo!("translate BinaryExpression at Kotlin line 81");
    }

    pub fn invalid_edge_on_extend_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 87").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 93");
        todo!("translate BinaryExpression at Kotlin line 94");
        todo!("translate BinaryExpression at Kotlin line 95");
        todo!("translate BinaryExpression at Kotlin line 96");
    }

    pub fn invalid_namespace_type_on_extend_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 102").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
        todo!("translate BinaryExpression at Kotlin line 110");
        todo!("translate BinaryExpression at Kotlin line 111");
    }
}
