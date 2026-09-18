// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/RequiredSelectionsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;
use crate::required_selections_are_schematically_valid::RequiredSelectionsAreInvalid;

// Kotlin line 14
pub struct RequiredSelectionsContractTest {

}

impl RequiredSelectionsContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unknown_query_value_fragment_field_raises_engine1_validation_exception(&self) {
        todo!("translate CallExpression at Kotlin line 18");
    }

    pub fn wrong_query_value_fragment_type_raises_engine1_validation_exception(&self) {
        todo!("translate CallExpression at Kotlin line 33");
    }

    pub fn selective_query_field_resolves_operation_and_required_selections_in_separate_calls(&self) {
        let details_count = AtomicInteger::new();
        let details_selections = ConcurrentHashMap::new_key_set();
        run_selective_query_field_with_resolver_and_checker_selections(details_count, details_selections);
        assert_eq!(2, details_count.get());
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), details_selections);
    }

    pub fn selective_required_selection_resolves_operation_and_required_selections_in_separate_calls(&self) {
        let details_count = AtomicInteger::new();
        let details_selections = ConcurrentHashMap::new_key_set();
        run_selective_required_selection_with_resolver_and_type_checker_selections(details_count, details_selections);
        assert_eq!(2, details_count.get());
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), details_selections);
    }

    pub fn selective_required_selection_is_resolved_independently_from_client_query_selection(&self) {
        let details_count = AtomicInteger::new();
        let details_selections = ConcurrentHashMap::new_key_set();
        run_selective_required_selection_with_client_selection(details_count, details_selections);
        assert_eq!(2, details_count.get());
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), details_selections);
    }

    pub fn non_selective_required_selection_receives_only_client_selections(&self) {
        let details_selections = ConcurrentHashMap::new_key_set();
        run_non_selective_required_selection_with_client_selection(details_selections);
        assert_eq!(set_of("a".to_owned()), details_selections);
    }

    pub fn selective_required_selection_is_resolved_independently_across_resolver_rss_variants(&self) {
        let details_count = AtomicInteger::new();
        let details_selections = ConcurrentHashMap::new_key_set();
        run_selective_required_selection_across_rss_variants(details_count, details_selections);
        assert_eq!(2, details_count.get());
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), details_selections);
    }

    pub fn mergeable_requirements_resolve_the_shared_field_twice(&self) {
        let bar_count = AtomicInteger::new();
        run_multiple_mergeable_requirements(bar_count);
        assert_eq!(2, bar_count.get());
    }

    pub fn nested_client_and_rss_merges_resolve_the_inner_selective_field_in_separate_calls(&self) {
        let inner_count = AtomicInteger::new();
        let inner_selections = ConcurrentHashMap::new_key_set();
        run_required_selections_through_nested_merges(inner_count, inner_selections);
        assert_eq!(2, inner_count.get());
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), inner_selections);
    }
}
