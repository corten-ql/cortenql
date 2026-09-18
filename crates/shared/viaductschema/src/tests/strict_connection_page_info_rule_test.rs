// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/StrictConnectionPageInfoRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 13
pub struct StrictConnectionPageInfoRuleTest {
    preamble: String,
    page_info_sdl: String,
}

impl StrictConnectionPageInfoRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent(), page_info_sdl: todo!("translate StringTemplateExpression at Kotlin line 19").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { SchemaValidator::new(vec![vec![StrictConnectionPageInfoRule::new()]])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }

    fn validate_page_info(&self, page_info_block: String) -> Inferred { validate(todo!("translate StringTemplateExpression at Kotlin line 34").trim_indent()) }

    pub fn valid_standard_page_info_has_no_interfaces_or_unions(&self) {
        validate_page_info(self.page_info_sdl).should_be_empty();
    }

    pub fn valid_page_info_implements_interface_is_allowed_without_this_rule(&self) {
        let errors = SchemaValidator::new(vec![vec![ConnectionPageInfoRule::new()]])::validate(ViaductSchema::from_type_definition_registry(todo!("translate StringTemplateExpression at Kotlin line 55").trim_indent()));
        errors.should_be_empty();
    }

    pub fn invalid_page_info_implements_an_interface(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 79").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 89");
        todo!("translate BinaryExpression at Kotlin line 90");
        todo!("translate BinaryExpression at Kotlin line 91");
    }

    pub fn invalid_page_info_is_a_member_of_a_union(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 97").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 103");
        todo!("translate BinaryExpression at Kotlin line 104");
        todo!("translate BinaryExpression at Kotlin line 105");
    }
}
