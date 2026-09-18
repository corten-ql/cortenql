// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/ParentFieldConstraintsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 14
pub struct ParentFieldConstraintsRuleTest {

}

impl ParentFieldConstraintsRuleTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn validate(&self, sdl: String, parent_directive_locations: String) -> Inferred { SchemaValidator::new(vec![vec![ParentFieldConstraintsRule::new()]])::validate(ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 21").trim_indent() + format!("\n{}", sdl))) }

    pub fn valid_nullable_and_non_null_composite_parent_fields(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 31").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_parent_field_cannot_have_arguments_or_list_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 50").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 60");
    }

    pub fn invalid_parent_field_must_return_composite_output_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 69").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 75");
        todo!("translate BinaryExpression at Kotlin line 76");
        todo!("translate BinaryExpression at Kotlin line 77");
    }

    pub fn invalid_parent_field_cannot_be_declared_on_input_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 83").trim_indent(), "FIELD_DEFINITION | INPUT_FIELD_DEFINITION".to_owned());
        todo!("translate BinaryExpression at Kotlin line 91");
    }

    pub fn invalid_parent_field_cannot_be_declared_on_interface(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 100").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
        todo!("translate BinaryExpression at Kotlin line 110");
        todo!("translate BinaryExpression at Kotlin line 111");
    }

    pub fn invalid_parent_field_cannot_implement_an_interface_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 117").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 125");
        todo!("translate BinaryExpression at Kotlin line 126");
        todo!("translate BinaryExpression at Kotlin line 127");
        todo!("translate BinaryExpression at Kotlin line 128");
    }

    pub fn invalid_parent_field_cannot_have_resolver_directive(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 141");
        todo!("translate BinaryExpression at Kotlin line 142");
        todo!("translate BinaryExpression at Kotlin line 143");
        todo!("translate BinaryExpression at Kotlin line 144");
    }

    pub fn invalid_parent_field_target_produced_by_closest_selective_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 150").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 157");
        todo!("translate BinaryExpression at Kotlin line 158");
        todo!("translate BinaryExpression at Kotlin line 159");
        todo!("translate BinaryExpression at Kotlin line 160");
    }

    pub fn invalid_parent_field_target_type_has_selective_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 166").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 173");
        todo!("translate BinaryExpression at Kotlin line 174");
        todo!("translate BinaryExpression at Kotlin line 175");
        todo!("translate BinaryExpression at Kotlin line 176");
    }

    pub fn valid_parent_field_target_produced_by_closest_non_selective_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 182").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_parent_field_can_target_interface_implemented_by_producer_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 195").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_parent_producer_field_can_be_list_or_nested_list(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 212").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_parent_field_child_can_be_reached_through_another_parent_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 229").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 243");
        todo!("translate BinaryExpression at Kotlin line 244");
        todo!("translate BinaryExpression at Kotlin line 245");
        todo!("translate BinaryExpression at Kotlin line 246");
    }

    pub fn invalid_parent_field_child_has_single_producer_from_wrong_parent_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 252").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 263");
        todo!("translate BinaryExpression at Kotlin line 264");
        todo!("translate BinaryExpression at Kotlin line 265");
        todo!("translate BinaryExpression at Kotlin line 266");
    }

    pub fn invalid_parent_field_child_has_no_producer_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 272").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 279");
        todo!("translate BinaryExpression at Kotlin line 280");
        todo!("translate BinaryExpression at Kotlin line 281");
        todo!("translate BinaryExpression at Kotlin line 282");
    }

    pub fn valid_parent_field_child_can_be_reached_through_multiple_fields_on_declared_parent_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 288").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_fields_returning_the_same_child_type_can_mix_singular_list_and_nested_list_shapes(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 304").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_types_containing_child_fields_all_implement_the_parent_interface(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 321").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_types_containing_child_fields_all_belong_to_the_parent_union(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 336").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_interface_field_can_return_child_from_an_incompatible_parent_type(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 351").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 360");
    }

    pub fn invalid_parent_field_target_reached_through_data_field_from_selective_resolver(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 366").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 374");
        todo!("translate BinaryExpression at Kotlin line 375");
        todo!("translate BinaryExpression at Kotlin line 376");
        todo!("translate BinaryExpression at Kotlin line 377");
    }

    pub fn valid_non_selective_closest_field_resolver_shields_selective_ancestor(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 383").trim_indent());
        errors.should_be_empty();
    }
}
