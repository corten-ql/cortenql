// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/DefaultSchemaValidatorTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 11
pub struct DefaultSchemaValidatorTest {

}

impl DefaultSchemaValidatorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_produce_no_errors_for_valid_schema(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        errors.should_be_empty();
    }

    pub fn should_detect_subscription_and_custom_scalar_violations(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 35").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 48");
        todo!("translate BinaryExpression at Kotlin line 49");
    }

    pub fn should_allow_viaduct_standard_scalars(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        errors.should_be_empty();
    }

    pub fn should_detect_module_level_directive_scalar_and_custom_scalar_violations(&self) {
        let module_directive_url = todo!("translate PostfixExpression at Kotlin line 80");
        let module_scalar_url = todo!("translate PostfixExpression at Kotlin line 81");
        let schema = ViaductSchema::from_type_definition_registry(vec![module_directive_url, module_scalar_url]);
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 86");
        todo!("translate BinaryExpression at Kotlin line 87");
    }

    pub fn should_detect_backing_data_field_missing_backing_data_directive(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 97").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 106");
    }

    pub fn should_detect_id_of_referencing_undefined_type(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 114").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 123");
    }

    pub fn should_detect_namespace_type_field_with_arguments(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 131").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 140");
    }

    pub fn should_detect_parent_field_constraint_violations(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 148").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 165");
    }

    pub fn should_detect_object_field_with_arguments_missing_resolver(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 174").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 181");
    }

    pub fn should_detect_connection_type_missing_edges_field(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 189").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 205");
    }

    pub fn should_detect_resolver_on_interface_field(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 213").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 229");
    }

    pub fn should_allow_type_level_resolver_on_node_object(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 237").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        errors.should_be_empty();
    }

    pub fn should_detect_type_level_resolver_on_non_node_object(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 256").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 267");
    }

    pub fn should_enforce_tenant_local_validation_in_the_default_oss_validator(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 275").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        todo!("translate BinaryExpression at Kotlin line 293");
    }

    pub fn should_skip_scope_consistency_validation_by_default(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 303").trim_indent());
        let errors = DefaultSchemaValidator::new()::validate(schema);
        errors.should_be_empty();
    }

    pub fn should_not_treat_wildcard_as_a_concrete_scope_requiring_a_field(&self) {
        let schema = ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 322").trim_indent());
        let errors = DefaultSchemaValidator::new(true)::validate(schema);
        errors.should_be_empty();
    }
}
