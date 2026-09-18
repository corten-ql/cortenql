// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/FromFieldVariablesAreNotConditionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::selection_set_variable::FromArgumentVariable;
use vd_engine_api::selection_set_variable::FromObjectFieldVariable;
use vd_engine_api::selection_set_variable::FromQueryFieldVariable;
use vd_engine_api::selection_set_variable::SelectionSetVariable;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::selections_parser::SelectionsParser;

// Kotlin line 18
pub struct FromFieldVariablesAreNotConditionsTest {

}

impl FromFieldVariablesAreNotConditionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invalid_object_field_variable_in_skip(&self) {
        todo!("translate CallExpression at Kotlin line 21");
    }

    pub fn invalid_query_field_variable_in_include(&self) {
        todo!("translate CallExpression at Kotlin line 33");
    }

    pub fn invalid_object_field_variable_used_in_a_query_selection_condition(&self) {
        todo!("translate CallExpression at Kotlin line 45");
    }

    pub fn invalid_condition_inside_a_nested_inline_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 58");
    }

    pub fn invalid_condition_inside_a_named_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 69");
    }

    pub fn valid_from_field_variable_used_as_a_field_argument(&self) {
        todo!("translate CallExpression at Kotlin line 80");
    }

    pub fn valid_from_argument_variable_in_a_condition(&self) {
        todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn valid_literal_condition_on_a_from_field_variable_source(&self) {
        todo!("translate CallExpression at Kotlin line 102");
    }

    pub fn valid_checker_provider_variable_shares_a_name_with_a_resolver_from_field_variable(&self) {
        todo!("translate CallExpression at Kotlin line 113");
    }

    pub fn invalid_validated_from_field_variable_in_a_condition(&self) {
        todo!("translate CallExpression at Kotlin line 125");
    }

    pub fn invalid_condition_on_a_fragment_spread(&self) {
        todo!("translate CallExpression at Kotlin line 140");
    }

    pub fn invalid_condition_on_a_repeated_fragment_spread(&self) {
        todo!("translate CallExpression at Kotlin line 151");
    }

    pub fn invalid_field_checker_with_its_own_from_field_variable_in_a_condition(&self) {
        todo!("translate CallExpression at Kotlin line 162");
    }

    pub fn invalid_type_checker_with_a_from_field_variable_in_a_condition(&self) {
        todo!("translate CallExpression at Kotlin line 175");
    }
}

pub struct FromFieldVariablesAreNotConditionsTest_Fixture {
    pub sdl: String,
    pub fn_: Inferred,
    pub schema: Inferred,
    pub validator: Inferred,
}

impl FromFieldVariablesAreNotConditionsTest_Fixture {
    pub fn new(sdl: String, fn_: Inferred) -> Self {
        Self { sdl, fn_, schema: EngineSchema::new(sdl.as_schema), validator: FromFieldVariablesAreNotConditions::new() }
    }

    pub fn assert_valid(&self, coordinate: Coordinate, object_selections: Option<String>, query_selections: Option<String>, variables: Vec<SelectionSetVariable>) {
        let reg = mk_reg(coordinate, object_selections, query_selections, variables);
        todo!("translate CallExpression at Kotlin line 203");
    }

    pub fn assert_invalid(&self, coordinate: Coordinate, object_selections: Option<String>, query_selections: Option<String>, variables: Vec<SelectionSetVariable>) -> InvalidVariableException {
        let reg = mk_reg(coordinate, object_selections, query_selections, variables);
        return todo!("translate CallExpression at Kotlin line 213");
    }

    fn mk_reg(&self, coordinate: Coordinate, object_selections: Option<String>, query_selections: Option<String>, variables: Vec<SelectionSetVariable>) -> MockRequiredSelectionSetRegistry {
        let var_resolvers = VariablesResolver::from_selection_set_variables(todo!("translate SafeQualifiedExpression at Kotlin line 223"), todo!("translate SafeQualifiedExpression at Kotlin line 224"), variables, false);
        return MockRequiredSelectionSetRegistry::builder()::todo!("translate CallExpression at Kotlin line 229")::build();
    }

    pub fn resolvers_for(&self, type_name: String, selections: String, variables: Vec<SelectionSetVariable>, for_checker: bool) -> Vec<VariablesResolver> { VariablesResolver::from_selection_set_variables(SelectionsParser::parse(type_name, selections), None, variables, for_checker) }

    pub fn validate(&self, coordinate: Coordinate, reg: MockRequiredSelectionSetRegistry) {
        self.validator.validate(RequiredSelectionsValidationCtx::new(coordinate.first, coordinate.second, reg));
    }

    pub fn validate_type(&self, type_name: String, reg: MockRequiredSelectionSetRegistry) {
        self.validator.validate(RequiredSelectionsValidationCtx::new(type_name, None, reg));
    }
}
