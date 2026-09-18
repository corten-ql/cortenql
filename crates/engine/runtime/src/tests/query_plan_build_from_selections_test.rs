// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/QueryPlanBuildFromSelectionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 24
pub struct QueryPlanBuildFromSelectionsTest {
    schema: Inferred,
}

impl QueryPlanBuildFromSelectionsTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 36")) }
    }

    fn mk_rss(&self, typename: String, selections: String, vars: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { create_engine_selection_set(SelectionsParser::parse(typename, selections), self.schema, vars) }

    fn mk_parameters(&self, query: String) -> Parameters { QueryPlan::Parameters::new(query, self.schema, RequiredSelectionSetRegistry::empty) }

    fn parent_type_name(&self) -> String { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 88")).name }

    pub fn builds_query_plan_from_simple_engine_selection_set(&self) { todo!("translate CallExpression at Kotlin line 92") }

    pub fn builds_query_plan_from_engine_selection_set_with_multiple_fields(&self) { todo!("translate CallExpression at Kotlin line 112") }

    pub fn builds_query_plan_from_nested_selections(&self) { todo!("translate CallExpression at Kotlin line 129") }

    pub fn throws_illegal_argument_exception_for_empty_engine_selection_set(&self) { todo!("translate CallExpression at Kotlin line 145") }

    pub fn caches_query_plan_for_identical_selections(&self) { todo!("translate CallExpression at Kotlin line 162") }

    pub fn produces_different_query_plans_for_different_selections(&self) { todo!("translate CallExpression at Kotlin line 177") }

    pub fn handles_engine_selection_set_with_inline_fragments(&self) { todo!("translate CallExpression at Kotlin line 190") }

    pub fn handles_engine_selection_set_with_variables(&self) { todo!("translate CallExpression at Kotlin line 203") }

    pub fn handles_engine_selection_set_with_aliased_fields(&self) { todo!("translate CallExpression at Kotlin line 221") }

    pub fn uses_different_cache_keys_for_different_parent_types(&self) { todo!("translate CallExpression at Kotlin line 239") }

    pub fn handles_engine_selection_set_with_fragment_spreads(&self) { todo!("translate CallExpression at Kotlin line 257") }
}
