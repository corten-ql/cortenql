// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/FromFieldVariablesHaveValidPathsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::selection_set_variable::FromObjectFieldVariable;
use vd_engine_api::selection_set_variable::FromQueryFieldVariable;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;

// Kotlin line 17
pub struct FromFieldVariablesHaveValidPathsTest {

}

impl FromFieldVariablesHaveValidPathsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_simple_selection(&self) {
        todo!("translate CallExpression at Kotlin line 20");
    }

    pub fn valid_nested_selection(&self) {
        todo!("translate CallExpression at Kotlin line 33");
    }

    pub fn valid_path_terminates_on_list_of_scalar(&self) {
        todo!("translate CallExpression at Kotlin line 46");
    }

    pub fn invalid_path_traverses_through_list(&self) {
        todo!("translate CallExpression at Kotlin line 59");
    }

    pub fn valid_path_uses_aliases(&self) {
        todo!("translate CallExpression at Kotlin line 73");
    }

    pub fn valid_path_uses_aliases_1(&self) {
        todo!("translate CallExpression at Kotlin line 86");
    }

    pub fn valid_path_uses_aliases_2(&self) {
        todo!("translate CallExpression at Kotlin line 99");
    }

    pub fn invalid_location_is_input_object(&self) {
        todo!("translate CallExpression at Kotlin line 112");
    }

    pub fn valid_location_is_input_field(&self) {
        todo!("translate CallExpression at Kotlin line 131");
    }

    pub fn valid_path_terminates_on_list_of_enums(&self) {
        todo!("translate CallExpression at Kotlin line 149");
    }

    pub fn valid_path_terminates_on_list_of_lists(&self) {
        todo!("translate CallExpression at Kotlin line 162");
    }

    pub fn invalid_path_terminates_on_object(&self) {
        todo!("translate CallExpression at Kotlin line 175");
    }

    pub fn invalid_path_terminates_on_list_of_object(&self) {
        todo!("translate CallExpression at Kotlin line 189");
    }

    pub fn valid_non_nullable_value_used_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 203");
    }

    pub fn invalid_nullable_value_used_non_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 216");
    }

    pub fn valid_nullable_value_used_in_non_nullable_location_with_default(&self) {
        todo!("translate CallExpression at Kotlin line 230");
    }

    pub fn invalid_effectively_nullable_value_used_non_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 243");
    }

    pub fn valid_nullable_value_used_in_oneof(&self) {
        todo!("translate CallExpression at Kotlin line 258");
    }

    pub fn valid_non_nullable_value_used_in_oneof(&self) {
        todo!("translate CallExpression at Kotlin line 276");
    }

    pub fn valid_nullable_value_used_in_nested_oneof(&self) {
        todo!("translate CallExpression at Kotlin line 294");
    }

    pub fn valid_non_nullable_value_used_in_nested_oneof(&self) {
        todo!("translate CallExpression at Kotlin line 313");
    }

    pub fn valid_nullable_value_used_in_deep_oneof(&self) {
        todo!("translate CallExpression at Kotlin line 332");
    }

    pub fn valid_non_nullable_value_used_in_deep_oneof(&self) {
        todo!("translate CallExpression at Kotlin line 351");
    }

    pub fn invalid_value_with_narrowing_type_condition_used_non_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 370");
    }

    pub fn invalid_value_with_narrowing_type_condition_used_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 391");
    }

    pub fn valid_path_value_includes_self_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 412");
    }

    pub fn valid_path_value_includes_widening_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 425");
    }

    pub fn invalid_path_value_with_abstract_abstract_spread_throws_error(&self) {
        todo!("translate CallExpression at Kotlin line 443");
    }

    pub fn valid_path_value_requires_merging(&self) {
        todo!("translate CallExpression at Kotlin line 463");
    }

    pub fn valid_path_value_requires_merging_1(&self) {
        todo!("translate CallExpression at Kotlin line 476");
    }

    pub fn valid_interface_fields_can_be_used_in_non_nullable_locations(&self) {
        todo!("translate CallExpression at Kotlin line 489");
    }

    pub fn valid_non_nullable_non_list_value_can_be_coerced_to_nullable_list(&self) {
        todo!("translate CallExpression at Kotlin line 507");
    }

    pub fn valid_non_nullable_non_list_value_can_be_coerced_to_non_nullable_list(&self) {
        todo!("translate CallExpression at Kotlin line 520");
    }

    pub fn valid_non_nullable_non_list_value_can_be_coerced_to_list_with_non_nullable_items(&self) {
        todo!("translate CallExpression at Kotlin line 533");
    }

    pub fn valid_nullable_non_list_value_can_be_coerced_to_nullable_list(&self) {
        todo!("translate CallExpression at Kotlin line 546");
    }

    pub fn valid_non_nullable_list_value_can_be_coerced_to_list_of_list(&self) {
        todo!("translate CallExpression at Kotlin line 559");
    }

    pub fn valid_nullable_list_value_can_be_coerced_to_list_of_list(&self) {
        todo!("translate CallExpression at Kotlin line 572");
    }

    pub fn invalid_terminal_list_has_incompatible_inner_type(&self) {
        todo!("translate CallExpression at Kotlin line 585");
    }

    pub fn valid_statically_included_selections_can_be_used_non_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 599");
    }

    pub fn invalid_statically_excluded_selections_cannot_be_used_non_nullably(&self) {
        todo!("translate CallExpression at Kotlin line 619");
    }

    pub fn valid_path_is_selected_in_other_rss_on_same_type(&self) {
        todo!("translate CallExpression at Kotlin line 639");
    }

    pub fn valid_path_is_selected_in_other_rss_on_different_type(&self) {
        todo!("translate CallExpression at Kotlin line 654");
    }

    pub fn invalid_path_matches_multiple_different_selections(&self) {
        todo!("translate CallExpression at Kotlin line 674");
    }

    pub fn sanity_check_runs_for_type_checker_rss(&self) {
        todo!("translate NamedFunction at Kotlin line 688");
    }

    pub fn invalid_fragment_spread_with_variable(&self) {
        todo!("translate CallExpression at Kotlin line 705");
    }

    pub fn invalid_fragment_spread_on_non_query_type(&self) {
        todo!("translate CallExpression at Kotlin line 719");
    }
}

pub struct FromFieldVariablesHaveValidPathsTest_Fixture {
    pub sdl: String,
    pub fn_: Inferred,
    pub schema: Inferred,
    pub validator: Inferred,
    coord: Coordinate,
}

impl FromFieldVariablesHaveValidPathsTest_Fixture {
    pub fn new(sdl: String, fn_: Inferred) -> Self {
        Self { sdl, fn_, schema: EngineSchema::new(sdl.as_schema), validator: FromFieldVariablesHaveValidPaths::new(self.schema), coord: todo!("derive property at Kotlin line 814") }
    }

    pub fn mk_reg(&self, coordinate: TypeOrFieldCoordinate, object_selections: Option<String>, object_variable_paths: HashMap<String, String>, query_selections: Option<String>, query_variable_paths: HashMap<String, String>) -> MockRequiredSelectionSetRegistry {
        let parsed_object_selections = todo!("translate SafeQualifiedExpression at Kotlin line 754");
        let parsed_query_selections = todo!("translate SafeQualifiedExpression at Kotlin line 755");
        let obj_vars = object_variable_paths.todo!("translate CallExpression at Kotlin line 756");
        let query_vars = query_variable_paths.todo!("translate CallExpression at Kotlin line 757");
        let var_resolvers = VariablesResolver::from_selection_set_variables(parsed_object_selections, parsed_query_selections, obj_vars + query_vars, false);
        return MockRequiredSelectionSetRegistry::builder()::todo!("translate CallExpression at Kotlin line 766")::build();
    }

    pub fn assert_all_valid(&self, reg: MockRequiredSelectionSetRegistry) {
        reg.entries.todo!("translate CallExpression at Kotlin line 793");
    }

    pub fn assert_one_invalid<T>(&self, reg: MockRequiredSelectionSetRegistry) -> T {
        assert!(reg.entries.len() == 1);
        let coord = reg.entries[0].coord;
        return assert_invalid(coord, reg);
    }

    pub fn assert_invalid<T>(&self, coord: Coordinate, reg: MockRequiredSelectionSetRegistry) -> T { todo!("translate CallExpression at Kotlin line 810") }

    pub fn validate(&self, coord: Coordinate, reg: RequiredSelectionSetRegistry) {
        self.validator.validate(RequiredSelectionsValidationCtx::new(coord.first, coord.second, reg));
    }
}
