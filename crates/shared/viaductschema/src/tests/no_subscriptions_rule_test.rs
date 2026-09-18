// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/NoSubscriptionsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct NoSubscriptionsRuleTest {
    validator: Inferred,
}

impl NoSubscriptionsRuleTest {
    pub fn new() -> Self {
        Self { validator: SchemaValidator::new(vec![vec![NoSubscriptionsRule::new()]]) }
    }

    pub fn schema_without_subscription_passes_validation(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent());
        let errors = self.validator.validate(schema);
        errors.should_be_empty();
    }

    pub fn schema_with_subscription_fails_with_descriptive_error(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 34").trim_indent());
        let errors = self.validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 42");
        todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn subscription_type_with_only_framework_dummy_field_passes_validation(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 56").trim_indent());
        let errors = self.validator.validate(schema);
        errors.should_be_empty();
    }

    pub fn error_location_includes_source_location_when_loaded_from_file(&self) {
        let schema_url = todo!("translate PostfixExpression at Kotlin line 69");
        let schema = ViaductSchema::from_type_definition_registry(vec![schema_url]);
        let errors = self.validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 74");
        todo!("translate BinaryExpression at Kotlin line 75");
    }

    pub fn schema_with_explicit_subscription_type_in_schema_definition_fails_validation(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 81").trim_indent());
        let errors = self.validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 93");
        todo!("translate CallExpression at Kotlin line 94");
    }

    pub fn multiple_subscription_fields_each_produce_a_separate_error(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 104").trim_indent());
        let errors = self.validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 116");
        todo!("translate BinaryExpression at Kotlin line 117");
        todo!("translate BinaryExpression at Kotlin line 118");
    }

    pub fn mix_of_framework_dummy_field_and_tenant_fields_reports_only_tenant_fields(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 124").trim_indent());
        let errors = self.validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 135");
        todo!("translate BinaryExpression at Kotlin line 136");
        todo!("translate BinaryExpression at Kotlin line 137");
    }
}
