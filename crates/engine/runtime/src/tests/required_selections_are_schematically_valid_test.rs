// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionsAreSchematicallyValidTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;

// Kotlin line 17
pub struct RequiredSelectionsAreSchematicallyValidTest {

}

impl RequiredSelectionsAreSchematicallyValidTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_simple(&self) {
        todo!("translate CallExpression at Kotlin line 20");
    }

    pub fn valid_variables(&self) {
        Fixture::new("type Query { x:Int, y(z:Int):Int }".to_owned())::assert_valid(todo!("translate BinaryExpression at Kotlin line 34"), format!("y(z:\{})", varz), vec![VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 36")))]);
    }

    pub fn invalid_selection_is_undefined(&self) {
        Fixture::new("type Query {x:Int}".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 43"), "y".to_owned())::assert_has_error(ValidationErrorType::field_undefined);
    }

    pub fn invalid_sub_selections_are_not_allowed(&self) {
        Fixture::new("type Query { x:Int, y:Int }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 50"), "y { __typename }".to_owned())::assert_has_error(ValidationErrorType::subselection_not_allowed);
    }

    pub fn invalid_sub_selections_are_missing(&self) {
        Fixture::new("type Query { x:Int, q:Query }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 57"), "q".to_owned())::assert_has_error(ValidationErrorType::subselection_required);
    }

    pub fn invalid_undefined_fragment(&self) {
        Fixture::new("type Query { x:Int }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 64"), "...Fragment".to_owned())::assert_has_error(ValidationErrorType::undefined_fragment);
    }

    pub fn invalid_illegal_fragment_spread(&self) {
        todo!("translate CallExpression at Kotlin line 70");
    }

    pub fn invalid_fragment_cycles(&self) {
        Fixture::new("type Query { x:Int, q:Query }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 89"), "fragment Main on Query { x, ...Main }".to_owned())::assert_has_error(ValidationErrorType::fragment_cycle);
    }

    pub fn invalid_bad_argument_types(&self) {
        Fixture::new("type Query { x:Int, y(z:Int):Int }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 96"), "y(z:\"str\")".to_owned())::assert_has_error(ValidationErrorType::wrong_type);
    }

    pub fn invalid_undefined_type_condition(&self) {
        Fixture::new("type Query { x:Int }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 103"), "... on Missing { x }".to_owned())::assert_has_error(ValidationErrorType::unknown_type);
    }

    pub fn invalid_illegal_inline_type_condition(&self) {
        Fixture::new("type Query { x:Int }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 110"), "... on String { x }".to_owned())::assert_has_error(ValidationErrorType::inline_fragment_type_condition_invalid);
    }

    pub fn invalid_illegal_fragment_definition_type_condition(&self) {
        Fixture::new("type Query { x:Int }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 118"), todo!("translate StringTemplateExpression at Kotlin line 119").trim_indent())::assert_has_error(ValidationErrorType::unknown_type);
    }

    pub fn invalid_unused_non_main_fragment(&self) {
        Fixture::new("type Query { x:Int }".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 131"), todo!("translate StringTemplateExpression at Kotlin line 132").trim_indent())::assert_has_error(ValidationErrorType::unused_fragment);
    }

    pub fn valid_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 142");
    }

    pub fn valid_parent_fields_can_be_selected_from_resolver_rss(&self) {
        todo!("translate CallExpression at Kotlin line 167");
    }

    pub fn valid_nested_parent_fields_can_be_selected_from_resolver_rss(&self) {
        todo!("translate CallExpression at Kotlin line 190");
    }

    pub fn invalid_parent_field_selections_still_validate_parent_fields(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 217").trim_indent())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 224"), todo!("translate StringTemplateExpression at Kotlin line 225").trim_indent())::assert_has_error(ValidationErrorType::field_undefined);
    }

    pub fn invalid_incorrect_oneof(&self) {
        todo!("translate CallExpression at Kotlin line 239");
    }

    pub fn invalid_null_value_used_non_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 252");
    }

    pub fn invalid_exception_message(&self) {
        Fixture::new("type Query {x:Int}".to_owned())::assert_invalid(todo!("translate BinaryExpression at Kotlin line 261"), "y".to_owned())::todo!("translate CallExpression at Kotlin line 262");
    }

    pub fn sanity_check_runs_for_type_checker_rss(&self) {
        todo!("translate CallExpression at Kotlin line 272");
    }

    fn assert_has_error(&self, validation_error_type: ValidationErrorType) {
        let validation_error = errors.todo!("translate CallExpression at Kotlin line 330").unwrap_or_else(|| fail(format!("No ValidationError generated for exception\n{}", this)));
        assert_eq!(validation_error_type, validation_error.validation_error_type);
    }
}

pub struct RequiredSelectionsAreSchematicallyValidTest_Fixture {
    pub sdl: String,
    pub fn_: Inferred,
    pub schema: Inferred,
    pub validator: Inferred,
}

impl RequiredSelectionsAreSchematicallyValidTest_Fixture {
    pub fn new(sdl: String, fn_: Inferred) -> Self {
        Self { sdl, fn_, schema: EngineSchema::new(todo!("translate StringTemplateExpression at Kotlin line 286").trim_indent().as_schema), validator: RequiredSelectionsAreSchematicallyValid::new(self.schema) }
    }

    pub fn assert_valid(&self, coord: Coordinate, selections: String, variables_resolvers: Vec<VariablesResolver>) {
        todo!("translate CallExpression at Kotlin line 302");
    }

    pub fn assert_invalid(&self, coord: Coordinate, selections: String, variables_resolvers: Vec<VariablesResolver>) -> RequiredSelectionsAreInvalid { todo!("translate CallExpression at Kotlin line 312") }

    pub fn validate(&self, coord: Coordinate, selections: String, variables_resolvers: Vec<VariablesResolver>) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(coord, selections, variables_resolvers)::build();
        let ctx = RequiredSelectionsValidationCtx::new(coord.first, coord.second, reg);
        self.validator.validate(ctx);
    }
}
