// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/NodeDataLoaderTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::tenant_module_metadata::TenantModuleMetadata;
use vd_engine_api::tests::mocks::MockNodeUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use crate::tests::context_mocks::ContextMocks;
use crate::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use crate::projected_engine_selection_set::ProjectedEngineSelectionSet;

// Kotlin line 24
pub struct NodeDataLoaderTest {
    id1: String,
    id2: String,
    pub schema: Inferred,
    selection_set_factory: Inferred,
}

impl NodeDataLoaderTest {
    pub fn new() -> Self {
        Self { id1: "1".to_owned(), id2: "2".to_owned(), schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 28").trim_indent()), selection_set_factory: EngineSelectionSetFactoryImpl::new(self.schema) }
    }

    pub fn loader_with_caching_disabled_resolves_every_load(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 39") }

    pub fn node_cache_survives_context_copies_and_is_fresh_in_shadow_forks(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 56") }

    pub fn node_resolver_is_the_caller_for_detached_work_it_starts(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 87") }

    pub fn node_cache_hit_does_not_invoke_the_resolver_with_another_caller_s_provenance(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 134") }

    pub fn covers_returns_true_for_exact_match(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "id bar".to_owned(), HashMap::new()));
        assert!(selector.covers(selector));
    }

    pub fn covers_returns_true_for_larger_selection_set(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "id bar foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a } bar".to_owned(), HashMap::new()));
        assert!(selector.covers(other));
    }

    pub fn covers_returns_false_for_different_nested_selections(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { b }".to_owned(), HashMap::new()));
        assert_false(selector.covers(other));
    }

    pub fn covers_returns_true_for_top_level_id(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "id".to_owned(), HashMap::new()));
        assert!(selector.covers(other));
    }

    pub fn covers_returns_true_for_aliased_top_level_id(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "nodeId: id".to_owned(), HashMap::new()));
        assert!(selector.covers(other));
    }

    pub fn covers_returns_true_for_top_level___typename(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "__typename".to_owned(), HashMap::new()));
        assert!(selector.covers(other));
    }

    pub fn covers_returns_true_for_aliased_top_level___typename(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "nodeType: __typename".to_owned(), HashMap::new()));
        assert!(selector.covers(other));
    }

    pub fn covers_returns_true_for_nested___typename(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { __typename }".to_owned(), HashMap::new()));
        assert!(selector.covers(other));
    }

    pub fn covers_returns_true_for_aliased_nested___typename(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { fooType: __typename }".to_owned(), HashMap::new()));
        assert!(selector.covers(other));
    }

    pub fn covers_returns_false_for_nested_id(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { a }".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "foo { id }".to_owned(), HashMap::new()));
        assert_false(selector.covers(other));
    }

    pub fn covers_returns_false_for_different_id(&self) {
        let selector = NodeResolverExecutor::Selector::new(self.id1, self.selection_set_factory.engine_selection_set("Test".to_owned(), "bar".to_owned(), HashMap::new()));
        let other = NodeResolverExecutor::Selector::new(self.id2, self.selection_set_factory.engine_selection_set("Test".to_owned(), "bar".to_owned(), HashMap::new()));
        assert_false(selector.covers(other));
    }

    pub fn selectors_compare_equal_when_one_side_holds_a_projected_selection_set(&self) {
        let projected_selections = self.selection_set_factory.engine_selection_set("Node".to_owned(), "id ... on Test { bar }".to_owned(), HashMap::new()).selection_set_for_type("Test".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 343"));
        let source_selections = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 345")).source_impl;
        let selector = NodeResolverExecutor::Selector::new("id1".to_owned(), source_selections);
        let other = NodeResolverExecutor::Selector::new("id1".to_owned(), projected_selections);
        assert_eq!(selector, other);
        assert_eq!(selector.hash_code(), other.hash_code());
    }

    pub fn load_by_key_reuses_cached_result(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 355") }

    pub fn load_by_key_resolves_again_when_cached_selections_do_not_cover_requested_selections(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 375") }

    pub fn load_by_key_caches_covering_selections_independently_for_each_id(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 396") }

    pub fn exact_reuse_serves_only_lookups_with_equal_selections(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 418") }

    fn selector(&self, selections: String, id: String) -> Inferred { NodeResolverExecutor::Selector::new(id, self.selection_set_factory.engine_selection_set("Test".to_owned(), selections, HashMap::new())) }
}
