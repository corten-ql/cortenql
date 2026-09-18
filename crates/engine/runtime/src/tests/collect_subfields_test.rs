// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CollectSubfieldsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 15
pub struct CollectSubfieldsTest {
    schema: Inferred,
    object_type: Inferred,
    empty_vars: Inferred,
}

impl CollectSubfieldsTest {
    pub fn new() -> Self {
        Self { schema: EngineSchema::new(todo!("translate StringTemplateExpression at Kotlin line 17").trim_indent().as_schema), object_type: self.schema.schema.get_object_type("Obj".to_owned()), empty_vars: CoercedVariables::empty_variables() }
    }

    pub fn reuses_collection_for_the_same_inputs_and_respects_changed_directive_variables(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 28").trim_indent(), self.schema);
        let collector = CollectFields::cached();
        let fields = collect_root(plan, collector).collected_fields_map.get_value("obj".to_owned()).occurrences;
        let collect = CollectSubfields::cached(CollectSubfields::default(collector));
        let show = CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 42")));
        let hide = CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 43")));
        let shown = collect(self.schema, self.object_type, fields, show, plan.fragments, false, true);
        let hidden = collect(self.schema, self.object_type, fields, hide, plan.fragments, false, true);
        assert_same(shown, collect(self.schema, self.object_type, fields, show, plan.fragments, false, true));
        assert_eq!(vec!["id".to_owned(), "name".to_owned(), "bio".to_owned()], shown.collected_fields_map.keys.to_list());
        assert_eq!("extra".to_owned(), shown.new_defer_usages.single().defer.label);
        assert_eq!(vec!["id".to_owned(), "bio".to_owned()], hidden.collected_fields_map.keys.to_list());
        assert!(hidden.new_defer_usages.is_empty());
        assert_null(hidden.enabled_defer);
    }

    pub fn cached_collection_keeps_inherited_defer_contexts_distinct(&self) {
        let plan = build_plan("{ obj { id ... @defer(label: \"nested\") { bio } } }".to_owned(), self.schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 59");
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = DeferUsage::new(mk_defer("B".to_owned()), None);
        let fields_a = vec![FieldDetails::new(field, a)];
        let fields_b = vec![FieldDetails::new(field, b)];
        let collect = CollectSubfields::cached();
        let result_a = collect(self.schema, self.object_type, fields_a, self.empty_vars, plan.fragments, false, true);
        let result_b = collect(self.schema, self.object_type, fields_b, self.empty_vars, plan.fragments, false, true);
        assert_same(a, result_a.new_defer_usages.single().parent);
        assert_same(b, result_b.new_defer_usages.single().parent);
        assert_same(a, result_a.collected_fields_map.get_value("id".to_owned()).occurrences.single().defer_usage);
        assert_same(b, result_b.collected_fields_map.get_value("id".to_owned()).occurrences.single().defer_usage);
    }

    pub fn subfields_preserve_each_parent_context_and_report_only_newly_encountered_defers(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 78").trim_indent(), self.schema);
        todo!("translate ForExpression at Kotlin line 94");
    }

    pub fn separate_field_collections_share_directive_identity_and_merge_subfields_as_ordered_sets(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 124").trim_indent(), self.schema);
        let fields = plan.selection_set.selections.filter_is_instance().todo!("translate CallExpression at Kotlin line 133");
        let cached = CollectSubfields::cached(CollectSubfields::default(CollectFields::cached()));
        todo!("translate ForExpression at Kotlin line 136");
    }

    pub fn subfields_collect_the_same_selection_set_separately_for_different_inherited_contexts(&self) {
        let plan = build_plan("{ obj { id ... @defer { name } } }".to_owned(), self.schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 159");
        let a = DeferUsage::new(mk_defer("A".to_owned()), None);
        let b = DeferUsage::new(mk_defer("B".to_owned()), None);
        todo!("translate ForExpression at Kotlin line 163");
    }

    pub fn subfields_skip_absent_and_empty_selection_sets(&self) {
        let plan = build_plan("{ obj { id } }".to_owned(), self.schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 176");
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        let fields = vec![FieldDetails::new(field.copy(None), usage), FieldDetails::new(field.copy(QueryPlan::selection_set::empty(self.object_type)), usage)];
        let unused_collector = todo!("translate CallExpression at Kotlin line 183");
        todo!("translate ForExpression at Kotlin line 186");
    }

    pub fn ordered_union_retains_distinct_defer_contexts_and_all_new_defer_usages(&self) {
        let plan = build_plan("{ obj { id name } }".to_owned(), self.schema);
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 199");
        let selection_set = check_not_null(field.selection_set);
        todo!("translate DestructuringDeclaration at Kotlin line 201");
        let inherited = DeferUsage::new(mk_defer("A".to_owned()), None);
        let nested = DeferUsage::new(mk_defer("B".to_owned()), None);
        let nested_under_a = DeferUsage::new(nested.defer, inherited);
        let immediate_id = FieldDetails::new(id, None);
        let deferred_id = FieldDetails::new(id, inherited);
        let immediate_name = FieldDetails::new(name, nested);
        let deferred_name = FieldDetails::new(name, nested_under_a);
        let results = map_of(todo!("translate BinaryExpression at Kotlin line 210"), todo!("translate BinaryExpression at Kotlin line 217"));
        let contexts = vec![];
        let parents = vec![FieldDetails::new(field, None), FieldDetails::new(field, inherited), FieldDetails::new(field, None)];
        let collect = CollectSubfields::default(todo!("translate CallExpression at Kotlin line 229"));
        let result = collect(self.schema, self.schema.schema.get_object_type("Obj".to_owned()), parents, self.empty_vars, plan.fragments, false, true);
        assert_eq!(vec![None, inherited, None], contexts);
        assert_eq!(vec!["name".to_owned(), "id".to_owned()], result.collected_fields_map.keys.to_list());
        assert_eq!(vec![immediate_name, deferred_name], result.collected_fields_map.get_value("name".to_owned()).occurrences);
        assert_eq!(vec![immediate_id, deferred_id], result.collected_fields_map.get_value("id".to_owned()).occurrences);
        assert_eq!(vec![nested, nested_under_a, nested], result.new_defer_usages);
    }

    fn collect_root(&self, plan: QueryPlan, collect_fields: CollectFields) -> Result { collect_fields(self.schema, plan.selection_set, self.empty_vars, self.schema.schema.query_type, plan.fragments, false, true, None) }

    fn collect_subfields(&self, plan: QueryPlan, fields: Vec<FieldDetails>, collect_fields: CollectFields) -> Result { CollectSubfields_default_collectFields::new(self.schema, self.object_type, fields, self.empty_vars, plan.fragments, false, true) }
}

pub struct CollectSubfieldsTest_GraphQLJsTests {

}

impl CollectSubfieldsTest_GraphQLJsTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn merges_parallel_fragments(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 263").trim_indent(), schema);
        todo!("translate ForExpression at Kotlin line 277");
    }

    pub fn separately_emits_defer_fragments_with_different_labels_with_varying_subfields(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 299").trim_indent(), schema);
        todo!("translate ForExpression at Kotlin line 308");
    }

    pub fn separately_emits_defer_fragments_with_varying_subfields_of_same_priorities_but_different_level_of_defers(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 328").trim_indent(), schema);
        todo!("translate ForExpression at Kotlin line 337");
    }

    pub fn bundles_varying_subfields_by_defer_combination_while_masking_a_nested_deferred_alias(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 360").trim_indent(), schema);
        todo!("translate ForExpression at Kotlin line 375");
    }
}
