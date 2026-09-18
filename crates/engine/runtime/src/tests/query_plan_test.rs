// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/QueryPlanTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_document;
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::selection_set_variable::FromObjectFieldVariable;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use crate::constraints::Constraints;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 65
pub struct QueryPlanTest {

}

impl QueryPlanTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn detects_defer_in_the_selected_operation_and_its_reachable_fragments(&self, document: String, expected: bool) {
        todo!("translate CallExpression at Kotlin line 82");
    }

    pub fn merge_preserves_metadata_from_selection_sets_without_fields(&self) {
        todo!("translate CallExpression at Kotlin line 89");
    }

    pub fn merge_narrows_abstract_parent_types_in_either_order_including_empty_selections(&self) {
        todo!("translate CallExpression at Kotlin line 112");
    }

    pub fn merge_rejects_incompatible_parent_types_even_when_selections_are_empty(&self) {
        todo!("translate CallExpression at Kotlin line 131");
    }

    pub fn merge_retains_the_parent_type_when_all_selections_are_empty(&self) {
        todo!("translate CallExpression at Kotlin line 143");
    }

    pub fn ast_conversion_preserves_shared_field_and_inline_fragment_children(&self) {
        todo!("translate CallExpression at Kotlin line 153");
    }

    pub fn ast_sharing_preserves_different_enclosing_field_types_in_either_order(&self) {
        todo!("translate CallExpression at Kotlin line 173");
    }

    pub fn scalar_field(&self) {
        todo!("translate CallExpression at Kotlin line 196");
    }

    pub fn field_with_directives(&self) {
        let mut skip_dir = GJDirective::new_directive()::name("skip".to_owned())::argument(Argument::new("if".to_owned(), VariableReference::of("var".to_owned())))::build();
        todo!("translate CallExpression at Kotlin line 216");
    }

    pub fn field_with_subselections(&self) {
        todo!("translate CallExpression at Kotlin line 238");
    }

    pub fn inline_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 264");
    }

    pub fn fragment_spread(&self) {
        todo!("translate CallExpression at Kotlin line 285");
    }

    pub fn query_plan_builder_stores_collection_variable_facts_for_fragment_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 327");
    }

    pub fn query_plan_builder_stores_variable_facts_for_fragment_definitions(&self) {
        todo!("translate CallExpression at Kotlin line 342");
    }

    pub fn query_plan_builder_builds_child_plans_for_field_required_selection_sets(&self) {
        todo!("translate CallExpression at Kotlin line 361");
    }

    pub fn query_plan_builder_builds_child_plans_for_concrete_fields_inside_inline_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 386");
    }

    pub fn query_plan_builder_field_child_plans_carry_origin_coordinate_for_resolver_and_checker_rss(&self) {
        todo!("translate CallExpression at Kotlin line 434");
    }

    pub fn query_plan_builder_parent_fields_stay_in_current_rss_plan(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 460").trim_indent();
        todo!("translate CallExpression at Kotlin line 466");
    }

    pub fn query_plan_builder_cycle_prevention_for_parent_field_required_selection(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 497").trim_indent();
        todo!("translate CallExpression at Kotlin line 503");
    }

    pub fn query_plan_builder_interface_field_child_plans_pin_origin_to_each_implementor(&self) {
        todo!("translate CallExpression at Kotlin line 536");
    }

    pub fn query_plan_factory_required_selection_sets_prune_impossible_sibling_implementation_branches(&self) {
        let registry = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 562"), todo!("translate StringTemplateExpression at Kotlin line 563").trim_indent())::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 571"), "z".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 574");
    }

    pub fn query_plan_builder_builds_child_plans_for_variables_with_required_selection_sets(&self) {
        let var_resolvers = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("vara".to_owned(), "z".to_owned())], false);
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 610"), format!("y(a:\{})", vara), var_resolvers)::build();
        todo!("translate CallExpression at Kotlin line 612");
    }

    pub fn query_plan_builder_prunes_variables_from_statically_dropped_fields(&self) {
        let var_resolver = CountingRequiredSelectionSetResolver::new("skipY".to_owned(), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), vec![], false));
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 668"), todo!("translate StringTemplateExpression at Kotlin line 669"), vec![var_resolver])::build();
        todo!("translate CallExpression at Kotlin line 674");
    }

    pub fn query_plan_builder_keeps_variables_from_active_conditional_directives(&self) {
        let var_resolver = CountingRequiredSelectionSetResolver::new("skipY".to_owned(), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), vec![], false));
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 697"), todo!("translate StringTemplateExpression at Kotlin line 698"), vec![var_resolver])::build();
        todo!("translate CallExpression at Kotlin line 703");
    }

    pub fn query_plan_builder_keeps_variables_from_active_field_arguments(&self) {
        let var_resolver = CountingRequiredSelectionSetResolver::new("value".to_owned(), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), vec![], false));
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 726"), todo!("translate StringTemplateExpression at Kotlin line 727"), vec![var_resolver])::build();
        todo!("translate CallExpression at Kotlin line 732");
    }

    pub fn query_plan_builder_prunes_statically_skippable_fragments(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 747"), todo!("translate StringTemplateExpression at Kotlin line 748").trim_indent())::build();
        todo!("translate CallExpression at Kotlin line 755");
    }

    pub fn query_plan_builder_prunes_variables_from_statically_skipped_fragment_spreads(&self) {
        let var_resolver = CountingRequiredSelectionSetResolver::new("value".to_owned(), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), vec![], false));
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 775"), todo!("translate StringTemplateExpression at Kotlin line 776").trim_indent(), vec![var_resolver])::build();
        todo!("translate CallExpression at Kotlin line 789");
    }

    pub fn query_plan_builder_propagates_variable_child_plans_from_nested_field_selections_without_rescanning_parent_field(&self) {
        let var_resolver = CountingRequiredSelectionSetResolver::new("vara".to_owned(), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), vec![], false));
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 813"), format!("container { y(a:\{}) }", vara), vec![var_resolver])::build();
        todo!("translate CallExpression at Kotlin line 819");
    }

    pub fn query_plan_builder_propagates_variable_child_plans_from_nested_inline_fragments_without_rescanning_parent_fragment(&self) {
        let var_resolver = CountingRequiredSelectionSetResolver::new("vara".to_owned(), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), vec![], false));
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 846"), format!("container { ... { y(a:\{}) } }", vara), vec![var_resolver])::build();
        todo!("translate CallExpression at Kotlin line 852");
    }

    pub fn query_plan_builder_propagates_variable_child_plans_from_nested_fragment_spreads(&self) {
        let var_resolver = CountingRequiredSelectionSetResolver::new("vara".to_owned(), RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), vec![], false));
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 879"), todo!("translate StringTemplateExpression at Kotlin line 880").trim_indent(), vec![var_resolver])::build();
        todo!("translate CallExpression at Kotlin line 892");
    }

    pub fn query_plan_builder_builds_child_plans_for_variables_with_required_selection_sets_for_inline_fragments(&self) {
        let var_resolvers = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("vara".to_owned(), "z".to_owned())], false);
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 919"), format!("fragment Main on Query { ... { y(a:\{}) } }", vara), var_resolvers)::build();
        todo!("translate CallExpression at Kotlin line 924");
    }

    pub fn query_plan_builder_builds_child_plans_for_inline_fragments_with_selection_based_variables(&self) {
        let var_resolvers = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("z".to_owned(), "z".to_owned())], false);
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 957"), format!("fragment Main on Query { ... @include(if:\{}) { y } }", z), var_resolvers)::build();
        todo!("translate CallExpression at Kotlin line 962");
    }

    pub fn query_plan_builder_builds_child_plans_for_variables_with_required_selection_sets_for_fragment_spread(&self) {
        let var_resolvers = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("vara".to_owned(), "z".to_owned())], false);
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 993"), format!("fragment Main on Query { ...T }  fragment T on Query { y(a:\{}) }", vara), var_resolvers)::build();
        todo!("translate CallExpression at Kotlin line 998");
    }

    pub fn query_plan_builder_builds_child_plans_for_fragment_spreads_with_selection_based_variables(&self) {
        let var_resolvers = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("z".to_owned(), "z".to_owned())], false);
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1041"), format!("fragment Main on Query { ...T @include(if:\{}) }  fragment T on Query { y }", z), var_resolvers)::build();
        todo!("translate CallExpression at Kotlin line 1046");
    }

    pub fn query_plan_builder_builds_child_plans_for_field_type_required_selection_sets(&self) {
        todo!("translate CallExpression at Kotlin line 1074");
    }

    pub fn query_plan_builder_builds_field_type_child_plans_for_all_possible_implementers_of_interface_from_schema(&self) {
        todo!("translate CallExpression at Kotlin line 1123");
    }

    pub fn query_plan_factory_cached_caches_plan_within_same_instance(&self) {
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query {x:Int}".to_owned().as_schema);
        let params = mk_qp_parameters("{__typename}".to_owned(), schema);
        todo!("translate CallExpression at Kotlin line 1203");
    }

    pub fn query_plan_factory_cached_use_cache_false_does_not_populate_the_cache_for_the_query_text(&self) {
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query {x:Int y:Int}".to_owned().as_schema);
        let params = mk_qp_parameters("{x y}".to_owned(), schema);
        todo!("translate CallExpression at Kotlin line 1215");
    }

    pub fn query_plan_factory_cached_use_cache_false_does_not_read_a_plan_cached_for_the_query_text(&self) {
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query {x:Int y:Int}".to_owned().as_schema);
        let params = mk_qp_parameters("{x y}".to_owned(), schema);
        todo!("translate CallExpression at Kotlin line 1229");
    }

    pub fn query_plan_factory_cached_maximum_size_bounds_document_plan_cache(&self) {
        let factory = QueryPlanFactory::Cached::new(1);
        let schema = EngineSchema::new("type Query {x:Int}".to_owned().as_schema);
        let first_query = "{a:x}".to_owned();
        let second_query = "{b:x}".to_owned();
        let first_params = mk_qp_parameters(first_query, schema);
        let second_params = mk_qp_parameters(second_query, schema);
        todo!("translate CallExpression at Kotlin line 1248");
    }

    pub fn query_plan_factory_cached_emits_cache_metrics_for_document_plans(&self) {
        let meter_registry = SimpleMeterRegistry::new();
        let factory = QueryPlanFactory::Cached::new(meter_registry);
        let schema = EngineSchema::new("type Query {x:Int}".to_owned().as_schema);
        let query = "{x}".to_owned();
        let params = mk_qp_parameters(query, schema);
        let document = query.as_document;
        todo!("translate CallExpression at Kotlin line 1271");
    }

    pub fn query_plan_factory_cached_emits_cache_metrics_for_parsed_selection_plans(&self) {
        let meter_registry = SimpleMeterRegistry::new();
        let factory = QueryPlanFactory::Cached::new(meter_registry);
        let schema = EngineSchema::new("type Query {x:Int}".to_owned().as_schema);
        let params = mk_qp_parameters("{x}".to_owned(), schema);
        let parsed_selections = SelectionsParser::parse("Query".to_owned(), "x".to_owned());
        todo!("translate CallExpression at Kotlin line 1328");
    }

    pub fn query_plan_factory_default_does_not_cache(&self) {
        let schema = EngineSchema::new("type Query {x:Int}".to_owned().as_schema);
        let params = mk_qp_parameters("{__typename}".to_owned(), schema);
        todo!("translate CallExpression at Kotlin line 1381");
    }

    pub fn query_plan_factory_cached_build_from_parsed_selections_overlays_execution_condition_without_invalidating_cache(&self) {
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query {x:Int}".to_owned().as_schema);
        let params = mk_qp_parameters("{__typename}".to_owned(), schema);
        let condition1 = todo!("translate CallExpression at Kotlin line 1393");
        let condition2 = todo!("translate CallExpression at Kotlin line 1394");
        let parsed_selections = SelectionsParser::parse("Query".to_owned(), "__typename".to_owned());
        todo!("translate CallExpression at Kotlin line 1396");
    }

    pub fn query_plan_factory_cached_same_rss_produces_same_query_plan_instance_within_a_build(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("ObjectA".to_owned(), "id".to_owned())::build();
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new(todo!("translate StringTemplateExpression at Kotlin line 1421").trim_indent().as_schema);
        let params = QueryPlan::Parameters::new("{x{id} y{id}}".to_owned(), schema, reg);
        let object_a = todo!("translate PostfixExpression at Kotlin line 1431");
        todo!("translate CallExpression at Kotlin line 1432");
    }

    pub fn query_plan_factory_cached_same_rss_produces_same_query_plan_instance_across_top_level_builds(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1452"), "z".to_owned())::build();
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query { x:Int z:Int }".to_owned().as_schema);
        let params = QueryPlan::Parameters::new("{x}".to_owned(), schema, reg);
        todo!("translate CallExpression at Kotlin line 1461");
    }

    pub fn query_plan_factory_cached_equivalent_rss_instances_get_distinct_required_selection_set_ids(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1483"), "z".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1484"), "z".to_owned())::build();
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query { x:Int y:Int z:Int }".to_owned().as_schema);
        let params = QueryPlan::Parameters::new("{x y}".to_owned(), schema, reg);
        let x_rss = reg.get_field_checker_required_selection_sets("Query".to_owned(), "x".to_owned()).single();
        let y_rss = reg.get_field_checker_required_selection_sets("Query".to_owned(), "y".to_owned()).single();
        todo!("translate CallExpression at Kotlin line 1496");
    }

    pub fn query_plan_factory_cached_cycle_prevention_still_works_with_rss_cache_direct_self_reference(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1515"), "x".to_owned())::build();
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query { x:Int }".to_owned().as_schema);
        let params = QueryPlan::Parameters::new("{x}".to_owned(), schema, reg);
        todo!("translate CallExpression at Kotlin line 1524");
    }

    pub fn query_plan_factory_cached_cycle_prevention_still_works_with_rss_cache_type_checker_self_reference(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("ObjectX".to_owned(), "y".to_owned())::build();
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new(todo!("translate StringTemplateExpression at Kotlin line 1550").trim_indent().as_schema);
        let params = QueryPlan::Parameters::new("{x{z}}".to_owned(), schema, reg);
        todo!("translate CallExpression at Kotlin line 1560");
    }

    pub fn query_plan_factory_cached_sub_plan_rss_is_not_globally_cached_with_cycle_local_context(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1586"), "b".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1587"), "a".to_owned())::build();
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query { a: Int b: Int }".to_owned().as_schema);
        let params = QueryPlan::Parameters::new(schema, reg);
        todo!("translate CallExpression at Kotlin line 1595");
    }

    pub fn query_plan_factory_cached_build_from_parsed_selections_preserves_attribution_per_call(&self) {
        let factory = QueryPlanFactory::Cached::new();
        let schema = EngineSchema::new("type Query { x:Int }".to_owned().as_schema);
        let params = mk_qp_parameters("{x}".to_owned(), schema);
        let parsed_selections = SelectionsParser::parse("Query".to_owned(), "x".to_owned());
        let resolver1 = ExecutionAttribution::from_resolver("ResolverOne".to_owned());
        let resolver2 = ExecutionAttribution::from_resolver("ResolverTwo".to_owned());
        todo!("translate CallExpression at Kotlin line 1642");
    }

    pub fn query_plan_builder_cycle_prevention_in_checker_rss_chains(&self) {
        let var_resolvers = VariablesResolver::from_selection_set_variables(SelectionsParser::parse("Query".to_owned(), "z".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("vara".to_owned(), "z".to_owned())], true);
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1671"), format!("y(a:\{})", vara), var_resolvers)::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 1675"), "zz".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1676"), "x".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 1678");
    }

    pub fn query_plan_builder_cycle_prevention_for_direct_self_reference(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1743"), "x".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 1745");
    }

    pub fn query_plan_builder_cycle_prevention_for_type_checker_self_reference(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("ObjectX".to_owned(), "y".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 1778");
    }

    pub fn query_plan_builder_interface_with_multiple_implementing_types(&self) {
        todo!("translate NamedFunction at Kotlin line 1834");
        let reg = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("A".to_owned(), "fragment Main on A { ...Frag1 } fragment Frag1 on I { x y z }".to_owned(), unique_var_resolvers("typeA".to_owned()))::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1844"), "fragment Main on A { ...Frag2 } fragment Frag2 on I { x y z }".to_owned(), unique_var_resolvers("Ax".to_owned()))::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1845"), "fragment Main on A { ...Frag2 } fragment Frag2 on I { x y z }".to_owned(), unique_var_resolvers("Ay".to_owned()))::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1846"), "v { v }".to_owned(), unique_var_resolvers("Az".to_owned()), "Query".to_owned())::type_checker_entry("B".to_owned(), "fragment Main on B { ...Frag1 } fragment Frag1 on I { x y z }".to_owned(), unique_var_resolvers("typeB".to_owned()))::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1848"), "fragment Main on B { ...Frag2 } fragment Frag2 on I { x y z }".to_owned(), unique_var_resolvers("Bx".to_owned()))::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1849"), "fragment Main on B { ...Frag2 } fragment Frag2 on I { x y z }".to_owned(), unique_var_resolvers("By".to_owned()))::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1850"), "v { v }".to_owned(), unique_var_resolvers("Bz".to_owned()), "Query".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 1853");
    }

    pub fn query_plan_can_be_built_with_custom_execution_condition(&self) {
        todo!("translate CallExpression at Kotlin line 1871");
    }

    pub fn child_query_plans_inherit_execution_condition_from_rss_not_parameters(&self) {
        let reg = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 1889"), "y".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 1892");
    }

    pub fn query_plan_defaults_to_always_execute_when_not_specified(&self) {
        todo!("translate CallExpression at Kotlin line 1916");
    }

    pub fn regression_collected_field_source_location_does_not_throw_for_fields_with_missing_source_location(&self) {
        let merged_field = MergedField::new_merged_field(GJField::new("field".to_owned()))::build();
        assert_null(merged_field.single_field.source_location);
        let cf = mk_collected_field("field".to_owned(), None, merged_field, vec![], FieldTypeChildPlans::empty, "type Query { field: Int }".to_owned().as_schema);
        assert_eq!(SourceLocation::empty, cf.source_location);
    }

    pub fn to_ast_selection_set_narrowed_nested_selection_set_keeps_its_type_condition(&self) {
        todo!("translate CallExpression at Kotlin line 1948");
    }

    pub fn to_ast_selection_set_narrowed_root_selection_set_is_wrapped_for_its_enclosing_type(&self) {
        todo!("translate CallExpression at Kotlin line 1960");
    }

    pub fn to_ast_selection_set_planned_selection_sets_are_not_rewrapped(&self) {
        todo!("translate CallExpression at Kotlin line 1971");
    }
}

pub struct QueryPlanTest_Fixture {
    pub sdl: String,
    pub required_selection_set_registry: RequiredSelectionSetRegistry,
    pub schema: GraphQLSchema,
    pub fn_: Inferred,
    pub query: GraphQLObjectType,
}

impl QueryPlanTest_Fixture {
    pub fn new(sdl: String, required_selection_set_registry: RequiredSelectionSetRegistry, schema: GraphQLSchema, fn_: Inferred) -> Self {
        Self { sdl, required_selection_set_registry, schema, fn_, query: schema.query_type }
    }

    pub fn build_plan(&self, doc: String) -> QueryPlan { build_plan(doc, EngineSchema::new(self.schema), self.required_selection_set_registry) }
}

// Kotlin line 1997
pub struct CountingRequiredSelectionSetResolver {
    pub variable_name: String,
    backing_required_selection_set: RequiredSelectionSet,
    pub required_selection_set_reads: i32,
    pub variable_names: HashSet<String>,
    pub required_selection_set: RequiredSelectionSet,
}

impl CountingRequiredSelectionSetResolver {
    pub fn new(variable_name: String, backing_required_selection_set: RequiredSelectionSet) -> Self {
        Self { variable_name, backing_required_selection_set, required_selection_set_reads: 0, variable_names: set_of(variable_name), required_selection_set: todo!("derive property at Kotlin line 2006") }
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { error("not used".to_owned()) }
}

// Kotlin line 2018
pub fn check_equals(exp: QueryPlan, act: QueryPlan) {
    check_equals(exp.selection_set, act.selection_set);
    check_equals(exp.fragments, act.fragments);
    act.variables_resolvers.should_have_size(exp.variables_resolvers.len());
    exp.variables_resolvers.zip(act.variables_resolvers).todo!("translate CallExpression at Kotlin line 2025");
}

// Kotlin line 2030
pub fn check_equals(exp: SelectionSet, act: SelectionSet) {
    act.selections.should_have_size(exp.selections.len());
    exp.selections.zip(act.selections).todo!("translate CallExpression at Kotlin line 2035");
}

// Kotlin line 2040
pub fn check_equals(exp: Fragments, act: Fragments) {
    assert_eq!(exp.map.len(), act.map.len());
    if exp.map.is_not_empty() {
        exp.todo!("translate CallExpression at Kotlin line 2046");
    };
}

// Kotlin line 2054
pub fn check_equals_variables_resolver(exp: VariablesResolver, act: VariablesResolver) {
    assert_eq!(exp, act);
}

// Kotlin line 2061
pub fn check_equals_selection(exp: Selection, act: Selection) {
    todo!("translate WhenExpression at Kotlin line 2065");
}

// Kotlin line 2095
pub fn check_equals_query_plan_list(exp: Vec<QueryPlan>, act: Vec<QueryPlan>) {
    act.should_have_size(exp.len());
    exp.zip(act).todo!("translate CallExpression at Kotlin line 2100");
}

// Kotlin line 2105
pub fn check_equals_field_child_plan_list(exp: Vec<FieldChildPlan>, act: Vec<FieldChildPlan>) {
    act.should_have_size(exp.len());
    exp.zip(act).todo!("translate CallExpression at Kotlin line 2110");
}

// Kotlin line 2116
pub fn check_equals(exp: FragmentDefinition, act: FragmentDefinition) {
    check_equals(exp.selection_set, act.selection_set);
    assert_eq!(exp.variable_references, act.variable_references);
}

// Kotlin line 2124
pub fn check_equals_node<T>(exp: T, act: T) {
    assert_eq!(AstPrinter::print_ast(exp), AstPrinter::print_ast(act));
}

// Kotlin line 2131
pub fn build_plan(doc: String, schema: EngineSchema, required_selection_set_registry: RequiredSelectionSetRegistry) -> QueryPlan { todo!("translate CallExpression at Kotlin line 2136") }

// Kotlin line 2142
pub fn mk_query_plan(selection_set: SelectionSet, fragments: Fragments, variables_resolvers: Vec<VariablesResolver>, child_plans: Vec<QueryPlan>, attribution: Option<ExecutionAttribution>) -> QueryPlan {
    let indexed_child_plans = child_plans.todo!("translate CallExpression at Kotlin line 2149");
    return QueryPlan::new(selection_set, fragments, variables_resolvers, indexed_child_plans.todo!("translate CallExpression at Kotlin line 2154"), indexed_child_plans.todo!("translate CallExpression at Kotlin line 2155"), attribution, ALWAYS_EXECUTE, vec![]);
}

// Kotlin line 2162
fn with_required_selection_set_id_for_test(receiver: QueryPlan) -> QueryPlan { if required_selection_set_id != None {
    self;
} else {
    copy(create_rss(todo!("translate SafeQualifiedExpression at Kotlin line 2166").unwrap_or_else(|| "Query".to_owned()), "__test".to_owned()).id);
} }

// Kotlin line 2169
fn result_keys(receiver: QueryPlan) -> Vec<String> { selection_set.selections.filter_is_instance().todo!("translate CallExpression at Kotlin line 2169") }

// Kotlin line 2171
pub fn mk_qp_parameters(doc: String, schema: EngineSchema, required_selection_set_registry: RequiredSelectionSetRegistry) -> Parameters { QueryPlan::Parameters::new(doc, schema, required_selection_set_registry) }

// Kotlin line 2182
pub fn mk_collected_field(response_key: String, selection_set: Option<SelectionSet>, merged_field: MergedField, child_plans: Vec<FieldChildPlan>, field_type_child_plans: FieldTypeChildPlans, schema: GraphQLSchema) -> CollectedField { CollectedField::new(merged_field.fields.todo!("translate CallExpression at Kotlin line 2191"), schema) }

// Kotlin line 2207
fn mk_field(result_key: String, constraints: Constraints, field: Option<GJField>, selection_set: Option<SelectionSet>, child_plans: Vec<FieldChildPlan>, field_type_child_plans: HashMap<GraphQLObjectType, Vec<QueryPlan>>) -> Inferred { QueryPlan::Field::new(result_key, constraints, field.unwrap_or_else(|| GJField::new(result_key)), selection_set, child_plans, field_type_child_plans_for(field_type_child_plans)) }

// Kotlin line 2223
fn field_type_child_plans_for(plans_by_type: HashMap<GraphQLObjectType, Vec<QueryPlan>>) -> FieldTypeChildPlans { if plans_by_type.is_empty() {
    FieldTypeChildPlans::empty;
} else {
    todo!("translate CallExpression at Kotlin line 2227");
} }

// Kotlin line 2230
fn conditional_directive_reference(name: String) -> Inferred { SelectionVariableReference::new(name, Kind::conditional_directive) }

// Kotlin line 2232
fn field_argument_reference(name: String) -> Inferred { SelectionVariableReference::new(name, Kind::field_argument) }

// Kotlin line 2234
fn directive_reference(name: String) -> Inferred { SelectionVariableReference::new(name, Kind::directive) }

// Kotlin line 2236
fn find_field(receiver: SelectionSet, result_key: String) -> Option<Field> { selections.todo!("translate CallExpression at Kotlin line 2237") }

// Kotlin line 2251
fn plan_for(receiver: QueryPlan, child_plan: FieldChildPlan) -> QueryPlan { plan_for(child_plan.required_selection_set_id) }

// Kotlin line 2253
fn plan_for(receiver: QueryPlan, required_selection_set_id: Id) -> QueryPlan { todo!("translate CallExpression at Kotlin line 2254") }

// Kotlin line 2258
async fn await_successful_cache_load(receiver: SimpleMeterRegistry) {
    todo!("translate CallExpression at Kotlin line 2260");
}

// Kotlin line 2267
pub fn counter_count(receiver: SimpleMeterRegistry, metric_name: String, tag_name: String, tag_value: String) -> f64 { todo!("translate CallExpression at Kotlin line 2272").count() }

// Kotlin line 2280
pub fn timer_count(receiver: SimpleMeterRegistry, metric_name: String, tag_name: String, tag_value: String) -> i64 { todo!("translate CallExpression at Kotlin line 2285").count() }

// Kotlin line 2293
pub fn gauge_value(receiver: SimpleMeterRegistry, metric_name: String) -> f64 { todo!("translate CallExpression at Kotlin line 2294").value() }

// Kotlin line 2301
fn eager_child_plans(receiver: QueryPlan) -> Vec<QueryPlan> { child_plan_ids.map(todo!("translate CallableReferenceExpression at Kotlin line 2301")) }

// Kotlin line 2303
pub fn mk_field_child_plans(origin_parent_type: String, origin_field_name: String, plans: QueryPlan) -> Vec<FieldChildPlan> {
    todo!("translate CallExpression at Kotlin line 2316");
    return plans.todo!("translate CallExpression at Kotlin line 2319");
}

// Kotlin line 2328
fn type_constraint(type_: GraphQLObjectType) -> Inferred { Constraints::new(vec![], vec![type_]) }
