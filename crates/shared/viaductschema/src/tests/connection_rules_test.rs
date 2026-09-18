// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/ConnectionRulesTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 16
pub struct ConnectionRulesTest {
    preamble: String,
    page_info_sdl: String,
}

impl ConnectionRulesTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 17").trim_indent(), page_info_sdl: todo!("translate StringTemplateExpression at Kotlin line 28").trim_indent() }
    }

    fn validate(&self, rules: Vec<ValidationRule>, sdl: String) -> Inferred { SchemaValidator::new(vec![rules])::validate(ViaductSchema::from_type_definition_registry(format!("{}\n{}", self.preamble, sdl))) }
}

pub struct ConnectionRulesTest_ConnectionTypeStructureRuleTest {
    rule: Inferred,
}

impl ConnectionRulesTest_ConnectionTypeStructureRuleTest {
    pub fn new() -> Self {
        Self { rule: ConnectionTypeStructureRule::new() }
    }

    fn validate(&self, sdl: String) -> Inferred { validate(vec![self.rule], sdl) }

    pub fn valid_connection_type_has_both_edges_and_page_info(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 46").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_connection_type_missing_edges_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 62").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 70");
        todo!("translate BinaryExpression at Kotlin line 71");
        todo!("translate BinaryExpression at Kotlin line 72");
        todo!("translate BinaryExpression at Kotlin line 73");
    }

    pub fn invalid_connection_type_edges_base_type_lacks_edge_directive(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 79").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 89");
        todo!("translate BinaryExpression at Kotlin line 90");
        todo!("translate BinaryExpression at Kotlin line 91");
        todo!("translate BinaryExpression at Kotlin line 92");
    }

    pub fn invalid_connection_type_missing_page_info_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 98").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 106");
        todo!("translate BinaryExpression at Kotlin line 107");
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
    }

    pub fn invalid_connection_type_has_nullable_page_info(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 115").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 125");
        todo!("translate BinaryExpression at Kotlin line 126");
        todo!("translate BinaryExpression at Kotlin line 127");
        todo!("translate BinaryExpression at Kotlin line 128");
    }

    pub fn invalid_connection_type_missing_both_edges_and_page_info(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 139");
        todo!("translate BinaryExpression at Kotlin line 140");
    }

    pub fn non_connection_type_is_not_validated(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 149").trim_indent());
        errors.should_be_empty();
    }
}

pub struct ConnectionRulesTest_ConnectionEdgeStructureRuleTest {
    rule: Inferred,
}

impl ConnectionRulesTest_ConnectionEdgeStructureRuleTest {
    pub fn new() -> Self {
        Self { rule: ConnectionEdgeStructureRule::new() }
    }

    fn validate(&self, sdl: String) -> Inferred { validate(vec![self.rule], sdl) }

    pub fn valid_edge_type_has_node_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 167").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_edge_type_missing_node_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 178").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 183");
        todo!("translate BinaryExpression at Kotlin line 184");
        todo!("translate BinaryExpression at Kotlin line 185");
        todo!("translate BinaryExpression at Kotlin line 186");
    }

    pub fn non_edge_type_is_not_validated(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 192").trim_indent());
        errors.should_be_empty();
    }

    pub fn multiple_edge_types_missing_node_field_each_produce_an_error(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 203").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 209");
        todo!("translate BinaryExpression at Kotlin line 210");
        todo!("translate BinaryExpression at Kotlin line 214");
        todo!("translate BinaryExpression at Kotlin line 215");
    }
}

pub struct ConnectionRulesTest_ConnectionPageInfoRuleTest {
    rule: Inferred,
}

impl ConnectionRulesTest_ConnectionPageInfoRuleTest {
    pub fn new() -> Self {
        Self { rule: ConnectionPageInfoRule::new() }
    }

    fn validate(&self, sdl: String) -> Inferred { validate(vec![self.rule], sdl) }

    fn validate_page_info(&self, page_info_block: String) -> Inferred { validate(todo!("translate StringTemplateExpression at Kotlin line 227").trim_indent()) }

    pub fn valid_page_info_conforms_to_relay_spec(&self) {
        let errors = validate_page_info(page_info_sdl);
        errors.should_be_empty();
    }

    pub fn invalid_page_info_missing_has_next_page(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 247").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 255");
        todo!("translate BinaryExpression at Kotlin line 256");
        todo!("translate BinaryExpression at Kotlin line 257");
    }

    pub fn invalid_page_info_missing_has_previous_page(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 263").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 271");
        todo!("translate BinaryExpression at Kotlin line 272");
        todo!("translate BinaryExpression at Kotlin line 273");
    }

    pub fn invalid_has_next_page_is_nullable(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 279").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 288");
        todo!("translate BinaryExpression at Kotlin line 289");
        todo!("translate BinaryExpression at Kotlin line 290");
        todo!("translate BinaryExpression at Kotlin line 291");
    }

    pub fn invalid_has_previous_page_is_not_boolean(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 297").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 306");
        todo!("translate BinaryExpression at Kotlin line 307");
        todo!("translate BinaryExpression at Kotlin line 308");
    }

    pub fn invalid_start_cursor_is_non_null(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 314").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 323");
        todo!("translate BinaryExpression at Kotlin line 324");
        todo!("translate BinaryExpression at Kotlin line 325");
        todo!("translate BinaryExpression at Kotlin line 326");
    }

    pub fn invalid_end_cursor_is_non_null(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 332").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 341");
        todo!("translate BinaryExpression at Kotlin line 342");
        todo!("translate BinaryExpression at Kotlin line 343");
    }

    pub fn invalid_page_info_missing_start_cursor_and_end_cursor(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 349").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 356");
        todo!("translate BinaryExpression at Kotlin line 357");
        todo!("translate BinaryExpression at Kotlin line 361");
        todo!("translate BinaryExpression at Kotlin line 362");
    }

    pub fn non_connection_type_does_not_trigger_page_info_validation(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 368").trim_indent());
        errors.should_be_empty();
    }

    pub fn connection_missing_page_info_field_skips_page_info_content_validation(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 381").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_page_info_has_extra_custom_field(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 393").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 403");
        todo!("translate BinaryExpression at Kotlin line 404");
        todo!("translate BinaryExpression at Kotlin line 405");
    }

    pub fn invalid_page_info_has_multiple_extra_custom_fields(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 411").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 422");
        todo!("translate BinaryExpression at Kotlin line 423");
        todo!("translate BinaryExpression at Kotlin line 424");
        todo!("translate BinaryExpression at Kotlin line 425");
    }

    pub fn invalid_page_info_field_has_arguments(&self) {
        let errors = validate_page_info(todo!("translate StringTemplateExpression at Kotlin line 431").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 440");
        todo!("translate BinaryExpression at Kotlin line 441");
        todo!("translate BinaryExpression at Kotlin line 442");
    }
}

pub struct ConnectionRulesTest_ConnectionArgumentsNullabilityRuleTest {
    rule: Inferred,
    connection_sdl: String,
}

impl ConnectionRulesTest_ConnectionArgumentsNullabilityRuleTest {
    pub fn new() -> Self {
        Self { rule: ConnectionArgumentsNullabilityRule::new(), connection_sdl: todo!("translate StringTemplateExpression at Kotlin line 452").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Inferred { validate(vec![self.rule], sdl) }

    pub fn valid_connection_pagination_args_are_nullable(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 464").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_first_arg_is_non_null_on_connection_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 477").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 482");
        todo!("translate BinaryExpression at Kotlin line 483");
        todo!("translate BinaryExpression at Kotlin line 484");
        todo!("translate BinaryExpression at Kotlin line 485");
    }

    pub fn invalid_after_arg_is_non_null_on_connection_field(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 491").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 496");
        todo!("translate BinaryExpression at Kotlin line 497");
        todo!("translate BinaryExpression at Kotlin line 498");
    }

    pub fn invalid_all_four_pagination_args_non_null_produce_four_errors(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 504").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 511");
        todo!("translate BinaryExpression at Kotlin line 512");
    }

    pub fn valid_non_null_pagination_arg_on_non_connection_field_is_allowed(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 518").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_non_pagination_non_null_arg_on_connection_field_is_allowed(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 528").trim_indent());
        errors.should_be_empty();
    }
}
