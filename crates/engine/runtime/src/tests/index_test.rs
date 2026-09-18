// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/IndexTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_document;
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;
use vd_engine_api::tests::mocks::create_rss;
use crate::constraints::Constraints;

// Kotlin line 25
pub struct IndexTest {
    parent_type: GraphQLObjectType,
    empty_ast: GJSelectionSet,
}

impl IndexTest {
    pub fn new() -> Self {
        Self { parent_type: GraphQLObjectType::new_object()::name("Query".to_owned())::build(), empty_ast: GJSelectionSet::new_selection_set()::build() }
    }

    fn query_plan(&self, child_plans: Vec<QueryPlan>, selection_set: SelectionSet, fragments: Fragments, base_index: QueryPlanIndex, required_selection_set_id: Option<Id>) -> QueryPlan { QueryPlan::new(selection_set, fragments, vec![], child_plans.todo!("translate CallExpression at Kotlin line 40"), base_index, ExecutionAttribution::default, ALWAYS_EXECUTE, vec![], required_selection_set_id) }
}

pub struct IndexTest_Companion {

}

impl IndexTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn index_of(&self, plans: Vec<QueryPlan>) -> QueryPlanIndex { plans.todo!("translate CallExpression at Kotlin line 49") }

    pub fn index_of(&self, plans: QueryPlan) -> QueryPlanIndex { index_of(plans.as_iterable()) }
}

pub struct IndexTest_GenericIndexTests {

}

impl IndexTest_GenericIndexTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_index_returns_null_for_unknown_keys(&self) {
        let index = Index::empty();
        assert_null(index.find("missing".to_owned()));
        assert_null(index["missing".to_owned()]);
    }

    pub fn builder_indexes_values_by_key(&self) {
        let index = Index::Builder::new()::add("one".to_owned(), 1)::add("two".to_owned(), 2)::build();
        assert_eq!(1, index.find("one".to_owned()));
        assert_eq!(2, index.find("two".to_owned()));
        assert_null(index.find("three".to_owned()));
    }

    pub fn operator_get_returns_the_same_value_as_find(&self) {
        let index = Index::Builder::new()::add("key".to_owned(), 1)::build();
        assert_eq!(index.find("key".to_owned()), index["key".to_owned()]);
    }

    pub fn merge_treats_empty_index_as_identity(&self) {
        let index = Index::Builder::new()::add("key".to_owned(), 1)::build();
        assert_same(index, Index::empty()::merge(index));
        assert_same(index, index.merge(Index::empty()));
    }

    pub fn merge_prefers_overrides_for_duplicate_keys(&self) {
        let base = Index::Builder::new()::add("key".to_owned(), 1)::build();
        let overrides = Index::Builder::new()::add("key".to_owned(), 2)::build();
        let index = base.merge(overrides);
        assert_eq!(2, index["key".to_owned()]);
    }
}

pub struct IndexTest_QueryPlanIndexTests {

}

impl IndexTest_QueryPlanIndexTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn subtree_index_indexes_plans_by_required_selection_set_id(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let child_plan = query_plan(rss.id);
        let root_plan = query_plan(vec![child_plan]);
        let index = root_plan.index;
        assert_same(child_plan, index.find(rss.id));
    }

    pub fn subtree_index_indexes_nested_child_plans(&self) {
        let rss1 = create_rss("Query".to_owned(), "foo".to_owned());
        let rss2 = create_rss("Query".to_owned(), "bar".to_owned());
        let grandchild = query_plan(rss2.id);
        let child = query_plan(rss1.id, vec![grandchild]);
        let root_plan = query_plan(vec![child]);
        let index = root_plan.index;
        assert_same(child, index.find(rss1.id));
        assert_same(grandchild, index.find(rss2.id));
    }

    pub fn subtree_index_prefers_the_nearest_plan_for_duplicate_required_selection_set_ids(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let descendant_plan = query_plan(rss.id);
        let direct_child_plan = query_plan(rss.id, vec![descendant_plan]);
        let root_plan = query_plan(vec![direct_child_plan]);
        let index = root_plan.index;
        assert_same(direct_child_plan, index.find(rss.id));
    }

    pub fn subtree_index_prefers_self_for_duplicate_required_selection_set_ids(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let child_plan = query_plan(rss.id);
        let root_plan = query_plan(rss.id, vec![child_plan]);
        let index = root_plan.index;
        assert_same(root_plan, index.find(rss.id));
    }

    pub fn query_plan_subtree_index_is_scoped_to_the_receiver_plan(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let descendant_plan = query_plan(rss.id);
        let direct_child_plan = query_plan(rss.id, vec![descendant_plan]);
        let root_plan = query_plan(vec![direct_child_plan]);
        assert_same(direct_child_plan, root_plan.index.find(rss.id));
        assert_same(descendant_plan, descendant_plan.index.find(rss.id));
    }

    pub fn subtree_index_indexes_field_child_plans_inside_named_fragments(&self) {
        let registry = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 174"), "y".to_owned())::build();
        let rss = registry.get_field_resolver_required_selection_sets("Query".to_owned(), "x".to_owned()).single();
        let document = todo!("translate StringTemplateExpression at Kotlin line 177").trim_indent();
        let plan = todo!("translate CallExpression at Kotlin line 186");
        let index = plan.index;
        assert_not_null(index.find(rss.id));
    }

    pub fn subtree_index_does_not_force_root_field_type_child_plan_indexing(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let field_type_child_plan = query_plan(rss.id);
        let mut evaluated_field_type_child_plans = false;
        let root_plan = query_plan(QueryPlan::SelectionSet::new(parent_type, QueryPlan::Field::new("poly".to_owned(), Constraints::unconstrained, GJField::new("poly".to_owned()), None, vec![], todo!("translate CallExpression at Kotlin line 216"))));
        let index = root_plan.index;
        assert_false(evaluated_field_type_child_plans);
        assert_null(index.find(rss.id));
    }

    pub fn subtree_index_indexes_fragment_child_plans_without_forcing_field_type_child_plans(&self) {
        let fragment_rss = create_rss("Query".to_owned(), "fragment".to_owned());
        let field_type_rss = create_rss("Query".to_owned(), "fieldType".to_owned());
        let fragment_child_plan = query_plan(fragment_rss.id);
        let field_type_child_plan = query_plan(field_type_rss.id);
        let fragment_index = index_of(fragment_child_plan);
        let mut evaluated_field_type_child_plans = false;
        let fragment_name = "QueryFragment".to_owned();
        let root_plan = query_plan(QueryPlan::SelectionSet::new(parent_type, QueryPlan::FragmentSpread::new(fragment_name, Constraints::unconstrained)), QueryPlan::Fragments::new(map_of(todo!("translate BinaryExpression at Kotlin line 246"))), fragment_index);
        let index = root_plan.index;
        assert_same(fragment_child_plan, index.find(fragment_rss.id));
        assert_false(evaluated_field_type_child_plans);
        assert_null(index.find(field_type_rss.id));
    }

    pub fn query_plan_index_merge_indexes_runtime_forced_plans_and_materialized_descendants_without_forcing_nested_field_type_child_plans(&self) {
        let base_rss = create_rss("Query".to_owned(), "base".to_owned());
        let runtime_rss = create_rss("Query".to_owned(), "runtime".to_owned());
        let child_rss = create_rss("Query".to_owned(), "child".to_owned());
        let field_child_rss = create_rss("Query".to_owned(), "fieldChild".to_owned());
        let nested_field_type_rss = create_rss("Query".to_owned(), "nestedFieldType".to_owned());
        let overridden_runtime_plan = query_plan(runtime_rss.id);
        let base_plan = query_plan(base_rss.id, vec![overridden_runtime_plan]);
        let materialized_child_plan = query_plan(child_rss.id);
        let field_materialized_child_plan = query_plan(field_child_rss.id);
        let nested_field_type_child_plan = query_plan(nested_field_type_rss.id);
        let mut evaluated_nested_field_type_child_plans = false;
        let runtime_plan = query_plan(runtime_rss.id, vec![materialized_child_plan], index_of(materialized_child_plan, field_materialized_child_plan), QueryPlan::SelectionSet::new(parent_type, QueryPlan::Field::new("poly".to_owned(), Constraints::unconstrained, GJField::new("poly".to_owned()), None, vec![FieldChildPlan::new(field_materialized_child_plan, todo!("translate BinaryExpression at Kotlin line 305"))], todo!("translate CallExpression at Kotlin line 306"))));
        let base_index = base_plan.index;
        let runtime_index = runtime_plan.index;
        let index = base_index.merge(runtime_index);
        assert_same(base_plan, index.find(base_rss.id));
        assert_same(runtime_plan, index.find(runtime_rss.id));
        assert_same(materialized_child_plan, index.find(child_rss.id));
        assert_same(field_materialized_child_plan, index.find(field_child_rss.id));
        assert_false(evaluated_nested_field_type_child_plans);
        assert_null(index.find(nested_field_type_rss.id));
    }

    pub fn empty_index_returns_null_for_every_required_selection_set_id(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let index: QueryPlanIndex = QueryPlanIndex::empty();
        assert_null(index.find(rss.id));
    }

    pub fn merge_treats_empty_index_as_identity(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let plan = query_plan(rss.id);
        let empty_index: QueryPlanIndex = QueryPlanIndex::empty();
        assert_same(plan.index, empty_index.merge(plan.index));
        assert_same(plan.index, plan.index.merge(empty_index));
    }

    pub fn merge_prefers_overlay_index_when_base_and_overlay_contain_same_required_selection_set_id(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let base_plan = query_plan(rss.id);
        let overlay_plan = query_plan(rss.id);
        let index = base_plan.index.merge(overlay_plan.index);
        assert_same(overlay_plan, index.find(rss.id));
    }

    pub fn flatten_index_indexes_all_plans(&self) {
        let foo_rss = create_rss("Query".to_owned(), "foo".to_owned());
        let bar_rss = create_rss("Query".to_owned(), "bar".to_owned());
        let foo_plan = query_plan(foo_rss.id);
        let bar_plan = query_plan(bar_rss.id);
        let index = vec![foo_plan, bar_plan].flatten_index();
        assert_same(foo_plan, index.find(foo_rss.id));
        assert_same(bar_plan, index.find(bar_rss.id));
    }

    pub fn subtree_index_returns_null_for_unknown_id(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let unknown_rss = create_rss("Query".to_owned(), "unknown".to_owned());
        let child_plan = query_plan(rss.id);
        let root_plan = query_plan(vec![child_plan]);
        let index = root_plan.index;
        assert_null(index.find(unknown_rss.id));
    }
}
