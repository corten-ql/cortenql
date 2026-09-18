// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CollectFieldsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;

// Kotlin line 29
pub struct CollectFieldsTest {
    empty_vars: Inferred,
}

impl CollectFieldsTest {
    pub fn new() -> Self {
        Self { empty_vars: CoercedVariables::empty_variables() }
    }

    fn build_origin_coordinate_fixture(&self) -> OriginCoordinateFixture {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 1639").as_engine_schema;
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1656"), "node { __typename }".to_owned(), "Query".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 1658"), "urn".to_owned())::build();
        let plan = build_plan("{node { id ... on HiveTable { urn } }}".to_owned(), schema, reg);
        let node_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1662");
        return OriginCoordinateFixture::new(schema.schema, schema, node_field, todo!("translate PostfixExpression at Kotlin line 1667"), plan.fragments, schema.schema.get_object_type("HiveTable".to_owned()), schema.schema.get_object_type("OtherNode".to_owned()));
    }

    fn collect_defers(&self, sdl: String, query: String, variables: CoercedVariables, incremental_execution_enabled: bool) -> Result {
        let schema = sdl.as_engine_schema;
        let plan = build_plan(query, schema);
        return CollectFields::default(schema, plan.selection_set, variables, schema.schema.query_type, plan.fragments, false, incremental_execution_enabled, None);
    }
}

pub struct CollectFieldsTest_MergedSelectionSetTests {

}

impl CollectFieldsTest_MergedSelectionSetTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn many_occurrences_reuse_shared_children_without_dropping_occurrences(&self) {
        let schema = "type Query { obj: Obj } type Obj { x: Int, child: Obj }".to_owned().as_engine_schema;
        let plan = build_plan("{ obj { alias: x ...F ... on Obj { child { x } } } } fragment F on Obj { x }".to_owned(), schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 41");
        let original = todo!("translate PostfixExpression at Kotlin line 42");
        let occurrences = todo!("translate CallExpression at Kotlin line 43");
        let collected = CollectedField::new(occurrences, schema.schema);
        let merged = todo!("translate PostfixExpression at Kotlin line 46");
        assert_same(original, merged);
        assert_same(occurrences, collected.occurrences);
        assert_same(merged, collected.selection_set);
        assert_eq!(3, original.selections.len());
        assert_same(original, field.selection_set);
    }

    pub fn distinct_child_identities_are_merged_once_in_encounter_order(&self) {
        let schema = "type Query { obj: Obj } type Obj { x: Int, child: Obj }".to_owned().as_engine_schema;
        let fields = build_plan("{ obj { x } obj { child { x } } }".to_owned(), schema).selection_set.selections.todo!("translate CallExpression at Kotlin line 59");
        let first = todo!("translate PostfixExpression at Kotlin line 60");
        let second = todo!("translate PostfixExpression at Kotlin line 61");
        let equal_but_distinct = first.copy();
        let occurrences = vec![fields[0], fields[1], fields[0], fields[0].copy(equal_but_distinct), fields[1]].todo!("translate CallExpression at Kotlin line 64");
        let collected = CollectedField::new(occurrences, schema.schema);
        let merged = todo!("translate PostfixExpression at Kotlin line 67");
        let expected = first.selections + second.selections + equal_but_distinct.selections;
        assert_eq!(expected.len(), merged.selections.len());
        expected.todo!("translate CallExpression at Kotlin line 71");
        assert_same(occurrences, collected.occurrences);
    }

    pub fn single_occurrence_reuses_its_selection_set(&self) {
        let schema = "type Query { obj: Query }".to_owned().as_engine_schema;
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 78");
        assert_same(field.selection_set, CollectedField::new(vec![FieldDetails::new(field, None)], schema.schema)::selection_set);
    }

    pub fn scalar_occurrences_have_no_selection_set(&self) {
        let schema = "type Query { x: Int }".to_owned().as_engine_schema;
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 86");
        assert_null(CollectedField::new(todo!("translate CallExpression at Kotlin line 88"), schema.schema)::selection_set);
    }

    pub fn rejects_mixed_subselection_flavors_in_either_order(&self) {
        let schema = "type Query { obj: Query }".to_owned().as_engine_schema;
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 94");
        let occurrences = vec![FieldDetails::new(field, None), FieldDetails::new(field.copy(None), None)];
        todo!("translate ForExpression at Kotlin line 97");
    }
}

pub struct CollectFieldsTest_DefaultTests {

}

impl CollectFieldsTest_DefaultTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn preserves_response_key_and_occurrence_order_across_fragments(&self) {
        let schema = "type Query { x: Int, y: Int }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 112").trim_indent(), schema);
        let root_fields = plan.selection_set.selections.filter_is_instance();
        let fragment_fields = plan.fragments.get_value("F".to_owned()).selection_set.selections.filter_is_instance();
        let result = CollectFields::default(schema, plan.selection_set, empty_vars, schema.schema.query_type, plan.fragments, false, false, None);
        let fields = result.collected_fields_map;
        assert_eq!(vec!["z".to_owned(), "a".to_owned(), "y".to_owned()], fields.keys.to_list());
        assert_eq!(vec!["z".to_owned(), "a".to_owned(), "y".to_owned()], fields.values.todo!("translate CallExpression at Kotlin line 134"));
        assert_eq!(vec![root_fields[0].field, fragment_fields[1].field, root_fields[3].field], fields.get_value("z".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 137"));
        assert_eq!(vec![fragment_fields[0].field, root_fields[2].field], fields.get_value("a".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 141"));
        assert_eq!(vec![root_fields[1].field], fields.get_value("y".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 143"));
        assert!(result.new_defer_usages.is_empty());
    }

    pub fn single_field(&self) {
        let schema = "type Query { x:Int }".to_owned().as_engine_schema;
        let plan = build_plan("{x}".to_owned(), schema);
        let x_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 151");
        let collected = CollectFields::default(schema, plan.selection_set, empty_vars, schema.schema.query_type, plan.fragments, false, false, None);
        check_equals(collected.collected_fields_map.values, vec![CollectedField::new(vec![FieldDetails::new(x_field, None)], schema.schema)]);
    }

    pub fn single_skipped_field(&self) {
        let schema = "type Query { x:Int }".to_owned().as_engine_schema;
        let mut plan = build_plan(format!("{x @skip(if:\{}) }", var), schema);
        let mut collected = CollectFields::default(schema, plan.selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 180"))), schema.schema.query_type, plan.fragments, false, false, None);
        check_equals(collected.collected_fields_map.values, vec![]);
        assert!(collected.new_defer_usages.is_empty());
    }

    pub fn mergeable_fields(&self) {
        let schema = "type Query { x:Int }".to_owned().as_engine_schema;
        let plan = build_plan("{x x}".to_owned(), schema);
        let x0 = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 199");
        let x1 = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 200");
        let collected = CollectFields::default(schema, plan.selection_set, empty_vars, schema.schema.query_type, plan.fragments, false, false, None);
        assert_eq!(vec![x0.field, x1.field], collected.collected_fields_map.values.single().occurrences.todo!("translate CallExpression at Kotlin line 213"));
        assert_eq!(vec![None, None], collected.collected_fields_map.values.single().occurrences.todo!("translate CallExpression at Kotlin line 214"));
        check_equals(collected.collected_fields_map.values, vec![CollectedField::new(vec![FieldDetails::new(x0, None), FieldDetails::new(x1, None)], schema.schema)]);
    }

    pub fn inline_fragment(&self) {
        let schema = "type Query { x:Int }".to_owned().as_engine_schema;
        let plan = build_plan("{ ... {x}}".to_owned(), schema);
        let x_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 227");
        let collected = CollectFields::default(schema, plan.selection_set, empty_vars, schema.schema.query_type, plan.fragments, false, false, None);
        check_equals(collected.collected_fields_map.values, vec![CollectedField::new(vec![FieldDetails::new(x_field, None)], schema.schema)]);
    }

    pub fn fragment_spread(&self) {
        let schema = "type Query { x:Int }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 253").trim_indent(), schema);
        let x_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 259");
        let collected = CollectFields::default(schema, plan.selection_set, empty_vars, schema.schema.query_type, plan.fragments, false, false, None);
        check_equals(collected.collected_fields_map.values, vec![CollectedField::new(vec![FieldDetails::new(x_field, None)], schema.schema)]);
    }

    pub fn filters_child_plans_to_constrained_type_and_root_types(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 282").as_engine_schema;
        let user_type = schema.schema.get_object_type("User".to_owned());
        let admin_type = schema.schema.get_object_type("Admin".to_owned());
        let query_type = schema.schema.query_type;
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 308"), "id".to_owned())::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 309"), "__typename".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 310"), "id".to_owned())::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 311"), "__typename".to_owned())::build();
        let plan = build_plan("{entity {restricted}}".to_owned(), schema, reg);
        let entity_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 315");
        let collected = CollectFields::default(schema, todo!("translate PostfixExpression at Kotlin line 319"), empty_vars, user_type, plan.fragments, false, false, None);
        let collected_restricted = collected.collected_fields_map.get_value("restricted".to_owned());
        let collected_restricted_parent_types = collected_restricted.child_plans.todo!("translate CallExpression at Kotlin line 330");
        collected_restricted_parent_types.should_have_size(2);
        todo!("translate BinaryExpression at Kotlin line 333");
        todo!("translate BinaryExpression at Kotlin line 334");
        todo!("translate BinaryExpression at Kotlin line 335");
        collected_restricted.field_type_child_plans.plans_for(query_type).should_have_size(0);
    }

    pub fn drops_sibling_implementor_rss_when_origin_coordinate_enforcement_is_on(&self) {
        let fx = build_origin_coordinate_fixture();
        let collected = CollectFields::default(fx.schema, fx.node_selection_set, empty_vars, fx.hive_table, fx.fragments, false, false, None);
        let collected_id = collected.collected_fields_map.values.todo!("translate CallExpression at Kotlin line 358");
        collected_id.child_plans.should_have_size(1);
        assert_eq!(todo!("translate BinaryExpression at Kotlin line 361"), collected_id.child_plans.single().origin_coordinate);
    }

    pub fn keeps_sibling_implementor_rss_when_killswitch_reverts_to_legacy_filter(&self) {
        let fx = build_origin_coordinate_fixture();
        let collected = CollectFields::default(fx.schema, fx.node_selection_set, empty_vars, fx.hive_table, fx.fragments, true, false, None);
        let collected_id = collected.collected_fields_map.values.todo!("translate CallExpression at Kotlin line 381");
        collected_id.child_plans.should_have_size(2);
        let origins = collected_id.child_plans.todo!("translate CallExpression at Kotlin line 385").to_set();
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 386"), todo!("translate BinaryExpression at Kotlin line 386")), origins);
    }

    pub fn keeps_own_implementor_rss_when_collecting_that_implementor(&self) {
        let fx = build_origin_coordinate_fixture();
        let collected = CollectFields::default(fx.schema, fx.node_selection_set, empty_vars, fx.other_node, fx.fragments, false, false, None);
        let collected_id = collected.collected_fields_map.values.todo!("translate CallExpression at Kotlin line 406");
        collected_id.child_plans.should_have_size(1);
        assert_eq!(todo!("translate BinaryExpression at Kotlin line 408"), collected_id.child_plans.single().origin_coordinate);
    }

    pub fn keeps_query_rooted_rss_whose_origin_matches_the_runtime_field(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 416").as_engine_schema;
        let reg = MockRequiredSelectionSetRegistry::builder()::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 422"), "z".to_owned())::build();
        let plan = build_plan("{x}".to_owned(), schema, reg);
        let collected = CollectFields::default(schema, plan.selection_set, empty_vars, schema.schema.query_type, plan.fragments, false, false, None);
        let collected_x = collected.collected_fields_map.values.todo!("translate CallExpression at Kotlin line 437");
        collected_x.child_plans.should_have_size(1);
        assert_eq!(todo!("translate BinaryExpression at Kotlin line 439"), collected_x.child_plans.single().origin_coordinate);
    }

    pub fn merges_same_response_key_fields_whose_declared_parent_types_are_an_interface_and_its_implementor(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 449").as_engine_schema;
        let mediation_sections = schema.schema.get_object_type("MediationSections".to_owned());
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 467").trim_indent(), schema);
        let configuration_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 477");
        let collected = CollectFields::default(schema, todo!("translate PostfixExpression at Kotlin line 481"), empty_vars, mediation_sections, plan.fragments, false, false, None);
        let collected_metadata = collected.collected_fields_map.values.todo!("translate CallExpression at Kotlin line 490");
        let merged_selection_set = require_not_null(collected_metadata.selection_set);
        assert_eq!(schema.schema.get_object_type("MediationMetadata".to_owned()), merged_selection_set.parent_type);
        let merged_field_names = merged_selection_set.selections.filter_is_instance().todo!("translate CallExpression at Kotlin line 494");
        todo!("translate BinaryExpression at Kotlin line 495");
        todo!("translate BinaryExpression at Kotlin line 496");
    }
}

pub struct CollectFieldsTest_CachedTests {

}

impl CollectFieldsTest_CachedTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn cache_retains_defer_errors_from_later_spreads_without_enabling_incremental_delivery(&self) {
        let schema = "type Query { x: Int }".to_owned().as_engine_schema;
        let query = todo!("translate StringTemplateExpression at Kotlin line 505");
        let plan = build_plan(query, schema);
        let mut collections = 0;
        let cache = CollectFields::todo!("translate CallExpression at Kotlin line 508");
        todo!("translate NamedFunction at Kotlin line 513");
        let disabled = collect(false);
        let enabled = collect(true);
        assert_null(disabled.enabled_defer);
        assert_eq!(SourceLocation::new(1, query.index_of("@defer".to_owned()) + 1), todo!("translate SafeQualifiedExpression at Kotlin line 527"));
        assert!(enabled.new_defer_usages.is_empty());
        assert_null(enabled.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
        assert_same(enabled, collect(true));
        assert_same(disabled, collect(false));
        assert_eq!(2, collections);
    }

    pub fn cache_distinguishes_inherited_contexts_by_identity(&self) {
        let schema = "type Query { obj: Query, x: Int, y: Int }".to_owned().as_engine_schema;
        let plan = build_plan("{ obj { x ... @defer(label: \"nested\") { y } } }".to_owned(), schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 539");
        let selection_set = check_not_null(field.selection_set);
        let supplied_contexts = vec![];
        let cache = CollectFields::todo!("translate CallExpression at Kotlin line 542");
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = a.copy();
        todo!("translate NamedFunction at Kotlin line 549");
        let immediate = collect(None);
        let in_a = collect(a);
        let in_b = collect(b);
        assert_eq!(a, b);
        assert_null(immediate.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
        assert_same(a, in_a.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
        assert_same(b, in_b.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
        assert_null(immediate.new_defer_usages.single().parent);
        assert_same(a, in_a.new_defer_usages.single().parent);
        assert_same(b, in_b.new_defer_usages.single().parent);
        assert_same(in_a.new_defer_usages.single(), in_a.collected_fields_map.get_value("y".to_owned()).occurrences.single().defer_usage);
        assert_same(in_b.new_defer_usages.single(), in_b.collected_fields_map.get_value("y".to_owned()).occurrences.single().defer_usage);
        assert_not_same(immediate, in_a);
        assert_not_same(in_a, in_b);
        assert_same(in_a, collect(a));
        assert_same(in_b, collect(b));
        let disabled = collect(a, false);
        assert_same(disabled, collect(b, false));
        assert_same(disabled, collect(None, false));
        assert_null(disabled.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
        assert!(disabled.new_defer_usages.is_empty());
        assert_same(a, supplied_contexts.last());
        assert_eq!(4, supplied_contexts.len());
    }

    pub fn subfield_collection_reuses_cached_parent_selections_in_encounter_order(&self) {
        let schema = "type Query { obj: Obj } type Obj { x: Int, y: Int }".to_owned().as_engine_schema;
        let plan = build_plan("{ obj { x } obj { y } }".to_owned(), schema);
        let fields = plan.selection_set.selections.filter_is_instance().todo!("translate CallExpression at Kotlin line 594");
        let mut collections = 0;
        let cache = CollectFields::todo!("translate CallExpression at Kotlin line 596");
        todo!("translate NamedFunction at Kotlin line 601");
        let first = collect(fields.take(1));
        let second = collect(fields.take_last(1));
        let forward = collect(fields);
        let reverse = collect(fields.reversed());
        assert_eq!(vec!["x".to_owned()], first.collected_fields_map.keys.to_list());
        assert_eq!(vec!["y".to_owned()], second.collected_fields_map.keys.to_list());
        assert_eq!(vec!["x".to_owned(), "y".to_owned()], forward.collected_fields_map.keys.to_list());
        assert_eq!(vec!["y".to_owned(), "x".to_owned()], reverse.collected_fields_map.keys.to_list());
        assert_same(first.collected_fields_map.get_value("x".to_owned()).occurrences.single(), collect(fields.take(1)).collected_fields_map.get_value("x".to_owned()).occurrences.single());
        assert_same(second.collected_fields_map.get_value("y".to_owned()).occurrences.single(), collect(fields.take_last(1)).collected_fields_map.get_value("y".to_owned()).occurrences.single());
        assert_eq!(forward.collected_fields_map.keys, collect(fields.todo!("translate CallExpression at Kotlin line 621")).collected_fields_map.keys);
        assert_eq!(reverse.collected_fields_map.keys, collect(fields.reversed()).collected_fields_map.keys);
        assert_eq!(2, collections);
    }

    pub fn subfield_collection_cache_follows_directive_variables_and_ignores_field_arguments(&self) {
        let schema = "type Query { obj: Obj } type Obj { id(value: Int): Int, name: String }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 630").trim_indent(), schema);
        let fields = plan.selection_set.selections.filter_is_instance().todo!("translate CallExpression at Kotlin line 638");
        let cache = CollectFields::cached();
        todo!("translate NamedFunction at Kotlin line 641");
        let included = collect("first".to_owned(), true, true);
        let excluded = collect("first".to_owned(), true, false);
        let relabeled = collect("second".to_owned(), true, true);
        let immediate = collect("first".to_owned(), false, true);
        assert_eq!(vec!["id".to_owned(), "name".to_owned()], included.collected_fields_map.keys.to_list());
        assert_eq!(vec!["id".to_owned()], excluded.collected_fields_map.keys.to_list());
        assert_eq!("first".to_owned(), included.new_defer_usages.single().defer.label);
        assert_eq!("second".to_owned(), relabeled.new_defer_usages.single().defer.label);
        assert_not_null(included.enabled_defer);
        assert_not_null(excluded.enabled_defer);
        assert_null(immediate.enabled_defer);
        assert_same(relabeled.new_defer_usages.single(), relabeled.collected_fields_map.get_value("name".to_owned()).occurrences.single().defer_usage);
        assert!(immediate.new_defer_usages.is_empty());
        assert_null(immediate.collected_fields_map.get_value("name".to_owned()).occurrences.single().defer_usage);
        let repeated = collect("first".to_owned(), true, true, 2);
        assert_same(included.new_defer_usages.single(), repeated.new_defer_usages.single());
        assert_same(included.collected_fields_map.get_value("id".to_owned()).occurrences.single(), repeated.collected_fields_map.get_value("id".to_owned()).occurrences.single());
        assert_eq!(excluded.collected_fields_map.keys, collect("first".to_owned(), true, false).collected_fields_map.keys);
        assert_same(relabeled.new_defer_usages.single(), collect("second".to_owned(), true, true).new_defer_usages.single());
        assert_same(immediate.collected_fields_map.get_value("name".to_owned()).occurrences.single(), collect("first".to_owned(), false, true).collected_fields_map.get_value("name".to_owned()).occurrences.single());
    }

    pub fn collect_returns_cached_result_for_same_parent_type_and_selection_set(&self) {
        let schema = "type Query { x: Int, y: String }".to_owned().as_schema;
        let plan = build_plan("{ x y }".to_owned(), EngineSchema::new(schema));
        let mut collections = 0;
        let cache = CollectFields::todo!("translate CallExpression at Kotlin line 684");
        let result1 = cache.collect_for_test(schema, plan.selection_set, empty_vars, schema.query_type, plan.fragments);
        let result2 = cache.collect_for_test(schema, plan.selection_set, empty_vars, schema.query_type, plan.fragments);
        result1.collected_fields_map.values.should_have_size(2);
        assert_eq!(vec!["x".to_owned(), "y".to_owned()], result1.collected_fields_map.keys.to_list());
        assert!(result1.new_defer_usages.is_empty());
        assert_same(result1, result2);
        assert_eq!(1, collections);
    }

    pub fn collect_separates_cache_entries_by_incremental_execution_flag(&self) {
        let schema = "type Query { x: Int }".to_owned().as_schema;
        let plan = build_plan("{ ... @defer(label: \"later\") { x } }".to_owned(), EngineSchema::new(schema));
        let collected_flags = vec![];
        let cache = CollectFields::todo!("translate CallExpression at Kotlin line 704");
        todo!("translate NamedFunction at Kotlin line 709");
        let disabled_result = collect(false);
        let enabled_result = collect(true);
        assert!(disabled_result.new_defer_usages.is_empty());
        assert_null(disabled_result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
        assert_eq!("later".to_owned(), enabled_result.new_defer_usages.single().defer.label);
        assert_same(enabled_result.new_defer_usages.single(), enabled_result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
        assert_not_same(disabled_result, enabled_result);
        assert_same(disabled_result, collect(false));
        assert_same(enabled_result, collect(true));
        assert_eq!(vec![false, true], collected_flags);
    }

    pub fn collect_keys_on_defer_conditions_in_fragment_spreads(&self) {
        let schema = "type Query { x: Int }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 728").trim_indent(), schema);
        let cache = CollectFields::cached();
        todo!("translate NamedFunction at Kotlin line 737");
        let disabled = collect(false);
        let enabled = collect(true);
        assert!(disabled.new_defer_usages.is_empty());
        assert_eq!(1, enabled.new_defer_usages.len());
    }

    pub fn collect_keys_on_defer_conditions_in_inline_fragments(&self) {
        let schema = "type Query { x: Int }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 758").trim_indent(), schema);
        let cache = CollectFields::cached();
        todo!("translate NamedFunction at Kotlin line 766");
        let disabled = collect(false);
        let enabled = collect(true);
        assert!(disabled.new_defer_usages.is_empty());
        assert_eq!(1, enabled.new_defer_usages.len());
    }

    pub fn collect_ignores_field_argument_variables_under_defer(&self) {
        let schema = "type Query { x(id: ID): Int }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 786"), schema);
        let cache = CollectFields::cached();
        todo!("translate NamedFunction at Kotlin line 789");
        let first = collect("1".to_owned());
        let second = collect("2".to_owned());
        assert_same(first, second);
    }

    pub fn defer_variables_in_child_selections_only_affect_the_child_collection_cache(&self) {
        let schema = EngineSchema::new("type Query { obj: Obj } type Obj { x: Int }".to_owned().as_schema);
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 808"), schema);
        let cache = CollectFields::cached();
        todo!("translate NamedFunction at Kotlin line 811");
        let root = collect(plan.selection_set, schema.schema.query_type, true);
        assert_same(root, collect(plan.selection_set, schema.schema.query_type, false));
        assert!(root.new_defer_usages.is_empty());
        let child_selection_set = check_not_null(root.collected_fields_map.get_value("obj".to_owned()).selection_set);
        let child_type = schema.schema.get_object_type("Obj".to_owned());
        let deferred_child = collect(child_selection_set, child_type, true);
        let immediate_child = collect(child_selection_set, child_type, false);
        assert_not_same(deferred_child, immediate_child);
        assert_eq!(1, deferred_child.new_defer_usages.len());
        assert!(immediate_child.new_defer_usages.is_empty());
    }

    pub fn collect_returns_different_results_for_different_parent_types(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 842").trim_indent().as_schema;
        let query_plan = build_plan("{ x }".to_owned(), EngineSchema::new(schema));
        let mutation_plan = build_plan("mutation { y }".to_owned(), EngineSchema::new(schema));
        let cache = CollectFields::cached();
        let query_result = cache.collect_for_test(schema, query_plan.selection_set, empty_vars, schema.query_type, query_plan.fragments);
        let mutation_result = cache.collect_for_test(schema, mutation_plan.selection_set, empty_vars, todo!("translate PostfixExpression at Kotlin line 852"), mutation_plan.fragments);
        query_result.collected_fields_map.values.should_have_size(1);
        mutation_result.collected_fields_map.values.should_have_size(1);
        assert_eq!("x".to_owned(), query_result.collected_fields_map.get_value("x".to_owned()).response_key);
        assert_eq!("y".to_owned(), mutation_result.collected_fields_map.get_value("y".to_owned()).response_key);
    }

    pub fn collect_uses_identity_based_cache_key(&self) {
        let schema = "type Query { x: Int }".to_owned().as_schema;
        let plan = build_plan("{ x }".to_owned(), EngineSchema::new(schema));
        let cache = CollectFields::cached();
        let result1 = cache.collect_for_test(schema, plan.selection_set, empty_vars, schema.query_type, plan.fragments);
        let result2 = cache.collect_for_test(schema, plan.selection_set, empty_vars, schema.query_type, plan.fragments);
        let result3 = cache.collect_for_test(schema, plan.selection_set, empty_vars, schema.query_type, plan.fragments);
        assert_same(result1, result2);
        assert_same(result2, result3);
    }

    pub fn collect_caches_nested_selection_sets_independently(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 877").trim_indent().as_schema;
        let plan = build_plan("{ foo { bar baz } }".to_owned(), EngineSchema::new(schema));
        let foo_type = schema.get_object_type("Foo".to_owned());
        let foo_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 883");
        let foo_selection_set = todo!("translate PostfixExpression at Kotlin line 884");
        let cache = CollectFields::cached();
        let query_result = cache.collect_for_test(schema, plan.selection_set, empty_vars, schema.query_type, plan.fragments);
        let foo_result = cache.collect_for_test(schema, foo_selection_set, empty_vars, foo_type, plan.fragments);
        query_result.collected_fields_map.values.should_have_size(1);
        foo_result.collected_fields_map.values.should_have_size(2);
        let foo_result_again = cache.collect_for_test(schema, foo_selection_set, empty_vars, foo_type, plan.fragments);
        assert_same(foo_result, foo_result_again);
    }

    pub fn collect_keys_nested_selection_sets_on_enclosing_directive_variables_but_ignores_enclosing_argument_variables(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 900").trim_indent().as_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 905").trim_indent(), EngineSchema::new(schema));
        let user_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 915");
        let user_selection_set = todo!("translate PostfixExpression at Kotlin line 916");
        let user_type = schema.get_object_type("User".to_owned());
        let cache = CollectFields::cached();
        let include_user_result = cache.collect_for_test(schema, user_selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 921"), todo!("translate BinaryExpression at Kotlin line 921"))), user_type, plan.fragments);
        let same_directive_different_argument_result = cache.collect_for_test(schema, user_selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 923"), todo!("translate BinaryExpression at Kotlin line 923"))), user_type, plan.fragments);
        let skip_user_result = cache.collect_for_test(schema, user_selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 925"), todo!("translate BinaryExpression at Kotlin line 925"))), user_type, plan.fragments);
        assert_eq!(vec!["id".to_owned(), "name".to_owned()], include_user_result.collected_fields_map.keys.to_list());
        assert_same(include_user_result, same_directive_different_argument_result);
        assert_not_same(include_user_result, skip_user_result);
        skip_user_result.collected_fields_map.values.should_have_size(0);
    }

    pub fn collect_keys_on_directive_variables_but_ignores_argument_only_variables(&self) {
        let schema = "type Query { x(id: ID): Int, y: Int }".to_owned().as_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 936"), EngineSchema::new(schema));
        let cache = CollectFields::cached();
        let first_result = cache.collect_for_test(schema, plan.selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 940"), todo!("translate BinaryExpression at Kotlin line 940"))), schema.query_type, plan.fragments);
        let same_directive_different_argument_result = cache.collect_for_test(schema, plan.selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 942"), todo!("translate BinaryExpression at Kotlin line 942"))), schema.query_type, plan.fragments);
        let different_directive_result = cache.collect_for_test(schema, plan.selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 944"), todo!("translate BinaryExpression at Kotlin line 944"))), schema.query_type, plan.fragments);
        assert_eq!("x".to_owned(), first_result.collected_fields_map.values.single().response_key);
        assert_same(first_result, same_directive_different_argument_result);
        assert_not_same(first_result, different_directive_result);
        assert_eq!("y".to_owned(), different_directive_result.collected_fields_map.values.single().response_key);
    }

    pub fn collect_keys_on_directive_variables_from_fragment_spreads_and_fragment_bodies(&self) {
        let schema = "type Query { x: Int, y: Int }".to_owned().as_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 956").trim_indent(), EngineSchema::new(schema));
        let cache = CollectFields::cached();
        let include_fragment_result = cache.collect_for_test(schema, plan.selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 971"), todo!("translate BinaryExpression at Kotlin line 971"))), schema.query_type, plan.fragments);
        let exclude_fragment_field_result = cache.collect_for_test(schema, plan.selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 973"), todo!("translate BinaryExpression at Kotlin line 973"))), schema.query_type, plan.fragments);
        let skip_fragment_result = cache.collect_for_test(schema, plan.selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 975"), todo!("translate BinaryExpression at Kotlin line 975"))), schema.query_type, plan.fragments);
        assert_eq!(vec!["y".to_owned(), "x".to_owned()], include_fragment_result.collected_fields_map.keys.to_list());
        assert_not_same(include_fragment_result, exclude_fragment_field_result);
        assert_eq!(vec!["y".to_owned()], exclude_fragment_field_result.collected_fields_map.keys.to_list());
        assert_not_same(include_fragment_result, skip_fragment_result);
        assert_eq!(vec!["y".to_owned()], skip_fragment_result.collected_fields_map.keys.to_list());
    }

    pub fn collect_ignores_directive_variables_in_type_pruned_fragments(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 986").trim_indent().as_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 993").trim_indent(), EngineSchema::new(schema));
        let node_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1007");
        let node_selection_set = todo!("translate PostfixExpression at Kotlin line 1008");
        let listing_type = schema.get_object_type("Listing".to_owned());
        let cache = CollectFields::cached();
        let include_name_result = cache.collect_for_test(schema, node_selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 1013"))), listing_type, plan.fragments);
        let skip_name_result = cache.collect_for_test(schema, node_selection_set, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 1015"))), listing_type, plan.fragments);
        assert_eq!("id".to_owned(), include_name_result.collected_fields_map.values.single().response_key);
        assert_same(include_name_result, skip_name_result);
    }
}

pub struct CollectFieldsTest_DeferTests {

}

impl CollectFieldsTest_DeferTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn fields_inherit_the_supplied_defer_context_through_fragments(&self) {
        let schema = "type Query { obj: Query, x: Int, y: Int, z: Int }".to_owned().as_engine_schema;
        let plan = build_plan("{ obj { x ...F ... on Query { z } } } fragment F on Query { y }".to_owned(), schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1028");
        let inherited = DeferUsage::new(mk_defer("parent".to_owned()), None);
        todo!("translate ForExpression at Kotlin line 1031");
    }

    pub fn new_defers_retain_the_supplied_parent_context(&self) {
        let schema = "type Query { obj: Query, x: Int, y: Int, z: Int }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 1054").trim_indent(), schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1060");
        let ancestor = DeferUsage::new(mk_defer("ancestor".to_owned()), None);
        let inherited = DeferUsage::new(mk_defer("parent".to_owned()), ancestor);
        todo!("translate ForExpression at Kotlin line 1064");
    }

    pub fn disabled_defer_directives_retain_the_supplied_parent_context(&self) {
        let schema = "type Query { obj: Query, x: Int, y: Int }".to_owned().as_engine_schema;
        let plan = build_plan("{ obj { ... @defer(if: false) { x } ...F @defer(if: false) } } fragment F on Query { y }".to_owned(), schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1092");
        let inherited = DeferUsage::new(mk_defer("parent".to_owned()), None);
        todo!("translate ForExpression at Kotlin line 1095");
    }

    pub fn disabled_incremental_execution_ignores_supplied_and_nested_defer_contexts(&self) {
        let schema = "type Query { obj: Query, x: Int, y: Int, z: Int }".to_owned().as_engine_schema;
        let plan = build_plan("{ obj { x ... @defer { y } ...F @defer } } fragment F on Query { z }".to_owned(), schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1121");
        let inherited = DeferUsage::new(mk_defer("parent".to_owned()), None);
        todo!("translate ForExpression at Kotlin line 1124");
    }

    pub fn separate_field_collections_have_equal_nested_defer_usages(&self) {
        let schema = "type Query { obj: Obj } type Obj { id: ID, name: String }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 1147").trim_indent(), schema);
        let fields = plan.selection_set.selections.filter_is_instance();
        todo!("translate ForExpression at Kotlin line 1160");
    }

    pub fn defer_equality_survives_other_collection_variables_while_labels_remain_current(&self) {
        let schema = "type Query { x: Int, y: Int }".to_owned().as_engine_schema;
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 1185"), schema);
        todo!("translate ForExpression at Kotlin line 1189");
    }

    pub fn defer_equality_is_independent_of_collector(&self) {
        let schema = "type Query { x: Int }".to_owned().as_engine_schema;
        let plan = build_plan("{ ... @defer { x } }".to_owned(), schema);
        todo!("translate ForExpression at Kotlin line 1224");
    }

    pub fn deferred_inline_fragment(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { x } }".to_owned());
        let usage = result.new_defer_usages.single();
        assert_null(usage.parent);
        assert_same(usage, result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn nested_defer_usages(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { ... @defer { x } } }".to_owned());
        assert_eq!(2, result.new_defer_usages.len());
        todo!("translate DestructuringDeclaration at Kotlin line 1259");
        assert_same(outer, inner.parent);
        assert_same(inner, result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn disabled_nested_defer_inherits_parent_usage(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { ... @defer(if: false) { x } } }".to_owned());
        assert_same(result.new_defer_usages.single(), result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn defer_in_field_subselections(&self) {
        let result = collect_defers("type Query { child: Child } type Child { x: Int }".to_owned(), "{ child { ... @defer { x } } }".to_owned());
        assert!(result.new_defer_usages.is_empty());
        assert_null(result.enabled_defer);
    }

    pub fn deferred_and_immediate_occurrences_of_the_same_field(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { x } x }".to_owned());
        let occurrences = result.collected_fields_map.get_value("x".to_owned()).occurrences;
        occurrences.should_have_size(2);
        assert_same(result.new_defer_usages.single(), occurrences[0].defer_usage);
        assert_null(occurrences[1].defer_usage);
    }

    pub fn deferred_fragment_spreads_reuse_shared_children_alongside_distinct_selections(&self) {
        let collected = collect_defers("type Query { foo: Foo } type Foo { x: Int, y: Int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1302").trim_indent()).collected_fields_map.get_value("foo".to_owned());
        collected.occurrences.should_have_size(3);
        todo!("translate DestructuringDeclaration at Kotlin line 1313");
        assert_same(first.field.selection_set, last.field.selection_set);
        assert_not_same(first.field.selection_set, middle.field.selection_set);
        collected.occurrences.todo!("translate CallExpression at Kotlin line 1316").should_contain_exactly("first".to_owned(), None, "second".to_owned());
        todo!("translate PostfixExpression at Kotlin line 1318").selections.todo!("translate CallExpression at Kotlin line 1318").should_contain_exactly("x".to_owned(), "y".to_owned());
    }

    pub fn true_defer_condition(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer(if: true) { x } }".to_owned());
        assert_eq!(1, result.new_defer_usages.len());
    }

    pub fn false_defer_condition(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer(if: false) { x } }".to_owned());
        assert!(result.new_defer_usages.is_empty());
        assert_null(result.enabled_defer);
        assert_null(result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn null_defer_condition(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer(if: null) { x } }".to_owned());
        assert_eq!(1, result.new_defer_usages.len());
    }

    pub fn true_variable_defer_condition(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1357"), CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 1358"))));
        assert_eq!(1, result.new_defer_usages.len());
    }

    pub fn false_variable_defer_condition(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1368"), CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 1369"))));
        assert!(result.new_defer_usages.is_empty());
        assert_null(result.enabled_defer);
        assert_null(result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn null_variable_defer_condition(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1381"), CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 1382"))));
        assert_eq!(1, result.new_defer_usages.len());
    }

    pub fn absent_variable_defer_condition(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1392"));
        assert_eq!(1, result.new_defer_usages.len());
    }

    pub fn literal_defer_label(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer(label: \"later\") { x } }".to_owned());
        assert_eq!("later".to_owned(), result.new_defer_usages.single().defer.label);
    }

    pub fn defer_on_skipped_inline_fragment(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1412"), CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 1413"))));
        assert!(result.new_defer_usages.is_empty());
        assert_null(result.enabled_defer);
        assert!(result.collected_fields_map.is_empty());
    }

    pub fn defer_on_excluded_fragment_spread(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ...F @include(if: false) @defer } fragment F on Query { x }".to_owned());
        assert!(result.new_defer_usages.is_empty());
        assert_null(result.enabled_defer);
        assert!(result.collected_fields_map.is_empty());
    }

    pub fn excluded_deferred_spread_does_not_mark_fragment_visited(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ...F @include(if: false) @defer ...F } fragment F on Query { x }".to_owned());
        assert_null(result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn defer_on_inapplicable_inline_fragment(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 1445").trim_indent().as_engine_schema;
        let plan = build_plan("{ node { ... on A @defer { x } } }".to_owned(), schema);
        let node = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1452");
        let result = CollectFields::default(schema, todo!("translate PostfixExpression at Kotlin line 1456"), empty_vars, schema.schema.get_object_type("B".to_owned()), plan.fragments, false, true, None);
        assert!(result.new_defer_usages.is_empty());
        assert_null(result.enabled_defer);
        assert!(result.collected_fields_map.is_empty());
    }

    pub fn defer_on_inapplicable_fragment_spread(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 1472").trim_indent().as_engine_schema;
        let plan = build_plan("{ node { ...F @defer } } fragment F on A { x }".to_owned(), schema);
        let node = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1479");
        let result = CollectFields::default(schema, todo!("translate PostfixExpression at Kotlin line 1483"), empty_vars, schema.schema.get_object_type("B".to_owned()), plan.fragments, false, true, None);
        assert!(result.new_defer_usages.is_empty());
        assert_null(result.enabled_defer);
        assert!(result.collected_fields_map.is_empty());
    }

    pub fn repeated_fragment_spread_in_the_same_defer_context(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { ...F ...F } } fragment F on Query { x }".to_owned());
        assert_same(result.new_defer_usages.single(), result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn fragment_spread_in_ancestor_and_nested_defer_contexts(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { ...F ... @defer { ...F } } } fragment F on Query { x }".to_owned());
        assert_eq!(2, result.new_defer_usages.len());
        assert_eq!(result.new_defer_usages, result.collected_fields_map.get_value("x".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 1515"));
    }

    pub fn fragment_spread_in_sibling_defer_contexts(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { ...F } ... @defer { ...F } } fragment F on Query { x }".to_owned());
        assert_eq!(2, result.new_defer_usages.len());
        assert_eq!(vec![None, None], result.new_defer_usages.todo!("translate CallExpression at Kotlin line 1526"));
        assert_eq!(result.new_defer_usages, result.collected_fields_map.get_value("x".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 1527"));
    }

    pub fn deferred_spread_after_non_deferred_visit(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ...F ...F @defer } fragment F on Query { x }".to_owned());
        assert!(result.new_defer_usages.is_empty());
        assert_not_null(result.enabled_defer);
        assert_null(result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn non_deferred_spread_after_deferred_visit(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ...F @defer ...F } fragment F on Query { x }".to_owned());
        assert_eq!(vec![result.new_defer_usages.single(), None], result.collected_fields_map.get_value("x".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 1549"));
    }

    pub fn deferred_inline_fragment_with_previously_visited_spread(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ...F ... @defer { ...F } } fragment F on Query { x }".to_owned());
        assert_eq!(1, result.new_defer_usages.len());
        assert_null(result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn distinct_unlabeled_defer_directives(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ...F @defer ...F @defer } fragment F on Query { x }".to_owned());
        assert_eq!(2, result.new_defer_usages.len());
        todo!("translate DestructuringDeclaration at Kotlin line 1571");
        assert_null(first.defer.label);
        assert_null(second.defer.label);
        assert_not_equals(first.defer, second.defer);
        assert_eq!(vec![first, second], result.collected_fields_map.get_value("x".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 1575"));
    }

    pub fn shared_deferred_spread_across_parent_contexts(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1582").trim_indent());
        assert_eq!(vec!["A".to_owned(), "shared".to_owned(), "B".to_owned()], result.new_defer_usages.todo!("translate CallExpression at Kotlin line 1589"));
        todo!("translate DestructuringDeclaration at Kotlin line 1590");
        assert_same(a, shared.parent);
        assert_same(shared, result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn inline_defer_with_incremental_execution_disabled(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ... @defer { x } }".to_owned(), false);
        assert!(result.new_defer_usages.is_empty());
        assert_not_null(result.enabled_defer);
        assert_null(result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }

    pub fn deferred_fragment_spreads_with_incremental_execution_disabled(&self) {
        let result = collect_defers("type Query { x: Int }".to_owned(), "{ ...F @defer ...F @defer } fragment F on Query { x }".to_owned(), false);
        assert!(result.new_defer_usages.is_empty());
        assert_not_null(result.enabled_defer);
        assert_null(result.collected_fields_map.get_value("x".to_owned()).occurrences.single().defer_usage);
    }
}

pub trait CollectFieldsTest_OriginCoordinateFixture {
    fn raw_schema(&self) -> GraphQLSchema;
    fn schema(&self) -> EngineSchema;
    fn node_field(&self) -> Field;
    fn node_selection_set(&self) -> SelectionSet;
    fn fragments(&self) -> Fragments;
    fn hive_table(&self) -> GraphQLObjectType;
    fn other_node(&self) -> GraphQLObjectType;
}

// Kotlin line 1695
fn collect_for_test(receiver: CollectFields, schema: GraphQLSchema, selection_set: SelectionSet, variables: CoercedVariables, parent_type: GraphQLObjectType, fragments: Fragments, incremental_execution_enabled: bool, defer_usage: Option<DeferUsage>) -> Result { invoke(EngineSchema::new(schema), selection_set, variables, parent_type, fragments, false, incremental_execution_enabled, defer_usage) }

// Kotlin line 1715
fn collect_subfields_for_test(receiver: CollectFields, schema: GraphQLSchema, fields: Vec<FieldDetails>, variables: CoercedVariables, object_type: GraphQLObjectType, fragments: Fragments, incremental_execution_enabled: bool) -> Result { CollectSubfields_default_this::new(EngineSchema::new(schema), object_type, fields, variables, fragments, false, incremental_execution_enabled) }

// Kotlin line 1733
pub fn as_engine_schema() -> EngineSchema { todo!("property initialization at Kotlin line 1733") }

// Kotlin line 1736
fn check_equals(exp: Vec<CollectedField>, act: Vec<CollectedField>) {
    act.should_have_size(exp.len());
    exp.zip(act).todo!("translate CallExpression at Kotlin line 1741");
}
