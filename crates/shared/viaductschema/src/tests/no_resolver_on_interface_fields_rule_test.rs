// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/NoResolverOnInterfaceFieldsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct NoResolverOnInterfaceFieldsRuleTest {
    preamble: String,
}

impl NoResolverOnInterfaceFieldsRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![NoResolverOnInterfaceFieldsRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    pub fn valid_object_fields_may_declare_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 26").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_interface_field_cannot_declare_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 48").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 65");
        todo!("translate BinaryExpression at Kotlin line 66");
        todo!("translate BinaryExpression at Kotlin line 67");
        todo!("translate BinaryExpression at Kotlin line 68");
        todo!("translate BinaryExpression at Kotlin line 69");
    }

    pub fn invalid_extended_interface_fields_cannot_declare_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 75").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 97");
        todo!("translate BinaryExpression at Kotlin line 98");
        errors.todo!("translate CallExpression at Kotlin line 102").join_to_string("\n".to_owned()).todo!("translate CallExpression at Kotlin line 102");
    }
}
