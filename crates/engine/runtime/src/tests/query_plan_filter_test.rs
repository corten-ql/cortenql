// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/QueryPlanFilterTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_document;
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::tests::mocks::MockVariablesResolver;
use vd_engine_api::tests::mocks::create_rss;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use crate::constraints::Constraints;
use crate::key_tree::KeyTree;
use crate::tests::key_tree_builder::build;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 37
pub struct QueryPlanFilterTest {

}

impl QueryPlanFilterTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn active_variable_collection_includes_spread_directives_without_requiring_fragment_definitions(&self) {
        todo!("translate CallExpression at Kotlin line 40");
    }

    pub fn spread_without_source_ast_contributes_no_retained_variables(&self) {
        todo!("translate CallExpression at Kotlin line 69");
    }

    pub fn filter_to_preserves_retained_field_ast_and_prunes_unused_variables(&self) {
        todo!("translate CallExpression at Kotlin line 81");
    }

    pub fn filter_to_preserves_every_active_occurrence_of_a_merged_response_key(&self) {
        todo!("translate CallExpression at Kotlin line 122");
    }

    pub fn filter_to_preserves_occurrences_from_distinct_defer_contexts(&self, incremental_execution_enabled: bool) {
        todo!("translate CallExpression at Kotlin line 167");
    }

    pub fn filter_to_retains_overlapping_field_occurrences_in_source_order(&self) {
        todo!("translate CallExpression at Kotlin line 197");
    }

    pub fn filter_to_ignores_requested_field_missing_from_source(&self) {
        todo!("translate CallExpression at Kotlin line 239");
    }

    pub fn filter_to_projects_reused_fragments_independently_at_each_path(&self) {
        todo!("translate CallExpression at Kotlin line 264");
    }

    pub fn filter_to_filters_inline_fragments_with_the_current_tree(&self) {
        todo!("translate CallExpression at Kotlin line 311");
    }

    pub fn filter_to_removes_resolved_inline_fragment_constraints_from_retained_fields(&self) {
        todo!("translate CallExpression at Kotlin line 338");
    }

    pub fn filter_to_removes_resolved_skip_constraints_from_retained_fields(&self) {
        todo!("translate CallExpression at Kotlin line 381");
    }

    pub fn filter_to_removes_inherited_constraints_while_preserving_field_directives(&self) {
        todo!("translate CallExpression at Kotlin line 424");
    }

    pub fn filter_to_removes_resolved_constraints_within_concrete_type_projections(&self) {
        todo!("translate CallExpression at Kotlin line 478");
    }

    pub fn filter_to_preserves_exact_selections_for_each_concrete_type(&self) {
        todo!("translate CallExpression at Kotlin line 526");
    }

    pub fn filter_to_projects_multiple_concrete_roots_from_an_explicit_nested_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 561");
    }

    pub fn filter_to_drops_statically_skipped_selections_even_when_present_in_tree(&self) {
        todo!("translate CallExpression at Kotlin line 598");
    }

    pub fn filter_to_preserves_conditionally_excluded_result_keys(&self) {
        todo!("translate CallExpression at Kotlin line 624");
    }

    pub fn filter_to_drops_fragment_spreads_whose_filtered_fragment_is_empty(&self) {
        todo!("translate CallExpression at Kotlin line 650");
    }

    pub fn filter_to_inlines_nested_fragments_and_keeps_their_active_variables(&self) {
        todo!("translate CallExpression at Kotlin line 684");
    }

    pub fn filtered_fields_expose_only_planned_selections_to_ast_consumers(&self) {
        todo!("translate CallExpression at Kotlin line 730");
    }

    pub fn filter_to_keeps_field_child_plans_scoped_to_retained_fields(&self) {
        let registry = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 782"), "y".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 783"), "x".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 786");
    }

    pub fn filter_to_keeps_active_variable_resolvers_and_required_selection_ids(&self) {
        let active_rss = create_rss("Foo".to_owned(), "x".to_owned());
        let inactive_rss = create_rss("Foo".to_owned(), "y".to_owned());
        let active_resolver = todo!("translate CallExpression at Kotlin line 818");
        let inactive_resolver = todo!("translate CallExpression at Kotlin line 821");
        todo!("translate CallExpression at Kotlin line 825");
    }

    pub fn filter_to_uses_the_tree_root_type_when_filtering_an_explicit_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 861");
    }

    pub fn filter_to_filters_collected_source_fields(&self) {
        todo!("translate CallExpression at Kotlin line 885");
    }

    pub fn filter_to_keeps_composite_terminal_fields_traversable(&self) {
        todo!("translate CallExpression at Kotlin line 922");
    }

    pub fn filter_to_retains_valid_typename_for_an_empty_composite_branch(&self) {
        todo!("translate CallExpression at Kotlin line 944");
    }
}

pub struct QueryPlanFilterTest_Fixture {
    pub sdl: String,
    registry: RequiredSelectionSetRegistry,
    pub test: Inferred,
    pub schema: Inferred,
    pub viaduct_schema: Inferred,
    pub query: GraphQLObjectType,
    pub foo: GraphQLObjectType,
}

impl QueryPlanFilterTest_Fixture {
    pub fn new(sdl: String, registry: RequiredSelectionSetRegistry, test: Inferred) -> Self {
        Self { sdl, registry, test, schema: sdl.as_schema, viaduct_schema: EngineSchema::new(self.schema), query: self.schema.query_type, foo: todo!("derive property at Kotlin line 980") }
    }

    pub fn build_plan(&self, doc: String) -> QueryPlan { todo!("translate CallExpression at Kotlin line 988") }

    pub fn filter_to(&self, shape: KeyTree, source: Option<SelectionSet>, variables: HashMap<String, Option<KotlinAny>>, incremental_execution_enabled: bool) -> QueryPlan {
        let context = QueryPlanFilterCtx::new(self.viaduct_schema, CoercedVariables::of(variables), incremental_execution_enabled);
        return filter_to(shape, context, source);
    }
}

// Kotlin line 1019
fn field_result_keys(receiver: SelectionSet) -> Vec<String> { selections.todo!("translate CallExpression at Kotlin line 1020") }

// Kotlin line 1027
fn field_selection_set(receiver: SelectionSet, result_key: String) -> Option<SelectionSet> {
    let field = selections.todo!("translate CallExpression at Kotlin line 1028");
    return todo!("translate WhenExpression at Kotlin line 1034");
}

// Kotlin line 1040
fn field_names(receiver: GJSelectionSet) -> Vec<String> { selections.filter_is_instance().todo!("translate CallExpression at Kotlin line 1040") }
