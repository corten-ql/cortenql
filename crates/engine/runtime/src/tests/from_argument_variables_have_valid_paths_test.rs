// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/FromArgumentVariablesHaveValidPathsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::variables_resolver::FromArgument;
use vd_engine_api::variables_resolver::Validated;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;

// Kotlin line 16
pub struct FromArgumentVariablesHaveValidPathsTest {

}

impl FromArgumentVariablesHaveValidPathsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_simple_argument_path(&self) {
        todo!("translate CallExpression at Kotlin line 19");
    }

    pub fn valid_nested_object_path(&self) {
        todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn valid_field_not_directly_on_query_object(&self) {
        todo!("translate CallExpression at Kotlin line 66");
    }

    pub fn valid_validated_argument_wrapper(&self) {
        todo!("translate CallExpression at Kotlin line 82");
    }

    pub fn invalid_type_mismatch_argument_types(&self) {
        todo!("translate CallExpression at Kotlin line 98");
    }

    pub fn invalid_empty_path(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 113");
        assert!(todo!("translate PostfixExpression at Kotlin line 117").contains("Argument path for variable `x` is empty".to_owned()));
    }

    pub fn invalid_argument_does_not_exist(&self) {
        todo!("translate CallExpression at Kotlin line 122");
    }

    pub fn invalid_field_does_not_exist_in_input_type(&self) {
        todo!("translate CallExpression at Kotlin line 136");
    }

    pub fn invalid_cannot_traverse_through_list_argument(&self) {
        todo!("translate CallExpression at Kotlin line 154");
    }

    pub fn invalid_cannot_traverse_through_list_input_field(&self) {
        todo!("translate CallExpression at Kotlin line 172");
    }

    pub fn invalid_cannot_traverse_non_object_type(&self) {
        todo!("translate CallExpression at Kotlin line 191");
    }

    pub fn invalid_nullness_checks(&self) {
        todo!("translate CallExpression at Kotlin line 205");
        todo!("translate CallExpression at Kotlin line 216");
    }

    pub fn from_argument_used_on_mutation_field(&self) {
        todo!("translate CallExpression at Kotlin line 234");
    }

    pub fn variable_reference_used_in_input_object_field(&self) {
        todo!("translate CallExpression at Kotlin line 257");
        todo!("translate CallExpression at Kotlin line 280");
    }

    pub fn variable_reference_used_in_directive_argument(&self) {
        todo!("translate CallExpression at Kotlin line 305");
        todo!("translate CallExpression at Kotlin line 324");
    }

    pub fn nullable_variable_used_in_non_nullable_location_with_default_value(&self) {
        todo!("translate CallExpression at Kotlin line 345");
    }

    pub fn one_of_input_nullability_validation(&self) {
        todo!("translate CallExpression at Kotlin line 368");
        todo!("translate CallExpression at Kotlin line 390");
    }

    pub fn valid_non_list_value_can_be_coerced_to_list_context(&self) {
        todo!("translate CallExpression at Kotlin line 414");
        todo!("translate CallExpression at Kotlin line 432");
        todo!("translate CallExpression at Kotlin line 450");
        todo!("translate CallExpression at Kotlin line 468");
    }

    pub fn valid_nullable_list_argument_used_where_the_same_list_type_is_expected(&self) {
        todo!("translate CallExpression at Kotlin line 488");
    }

    pub fn invalid_nullable_list_argument_used_where_a_non_null_list_is_expected(&self) {
        todo!("translate CallExpression at Kotlin line 510");
    }

    pub fn invalid_nullable_single_value_to_non_null_list_items(&self) {
        todo!("translate CallExpression at Kotlin line 529");
    }

    pub fn invalid_list_value_used_in_non_list_context(&self) {
        todo!("translate CallExpression at Kotlin line 550");
    }

    pub fn invalid_fragment_spread_with_variable(&self) {
        todo!("translate CallExpression at Kotlin line 572");
    }

    pub fn invalid_fragment_spread_on_non_query_type(&self) {
        todo!("translate CallExpression at Kotlin line 584");
    }
}

pub struct FromArgumentVariablesHaveValidPathsTest_Fixture {
    pub sdl: String,
    pub fn_: Inferred,
    pub schema: Inferred,
    pub validator: Inferred,
}

impl FromArgumentVariablesHaveValidPathsTest_Fixture {
    pub fn new(sdl: String, fn_: Inferred) -> Self {
        Self { sdl, fn_, schema: EngineSchema::new(sdl.as_schema), validator: FromArgumentVariablesHaveValidPaths::new(self.schema) }
    }

    pub fn assert_valid(&self, coord: Coordinate, selections: String, variables_resolvers: Vec<VariablesResolver>) {
        todo!("translate CallExpression at Kotlin line 615");
    }

    pub fn assert_invalid(&self, coord: Coordinate, selections: String, variables_resolvers: Vec<VariablesResolver>) -> InvalidVariableException { todo!("translate CallExpression at Kotlin line 625") }

    pub fn validate(&self, coord: Coordinate, selections: String, variables_resolvers: Vec<VariablesResolver>) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(coord, selections, variables_resolvers)::build();
        let ctx = RequiredSelectionsValidationCtx::new(coord.first, coord.second, reg);
        self.validator.validate(ctx);
    }
}
