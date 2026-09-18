// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/RootFieldReferenceResolutionContract.kt
use std::collections::{HashMap, HashSet};
use crate::caller::Caller;
use crate::engine_object_data::EngineObjectData;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::feature_test::fetch_as;

// Kotlin line 21
pub trait RootFieldReferenceResolutionContract {
    fn execute_nested_namespace_reference(&self) -> ExecutionResult {
        let module = todo!("translate CallExpression at Kotlin line 24");
        return execute_query(module, "{ product { name price } }".to_owned());
    }
    fn execute_factory_failure(&self) -> ExecutionResult {
        let module = todo!("translate CallExpression at Kotlin line 55");
        return execute_query(module, "{ item { label } }".to_owned());
    }
    fn nested_namespace_reference_resolves_factory_result(&self) {
        let result = execute_nested_namespace_reference();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 85")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.is_empty());
    }
    fn factory_failure_appears_at_reference_field(&self) {
        let result = execute_factory_failure();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 92")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.todo!("translate CallExpression at Kotlin line 93"));
    }
    fn caller_is_derived_from_resolver_object_traversal(&self) {
        let mut caller: Option<Caller> = None;
        todo!("translate CallExpression at Kotlin line 100");
        assert_eq!(Caller::new(None, "Query".to_owned(), "description".to_owned()), caller);
    }
    fn caller_is_the_resolver_that_produced_the_object_not_an_enclosing_resolver(&self) {
        let mut factory_caller: Option<Caller> = None;
        let mut localized_string_caller: Option<Caller> = None;
        todo!("translate CallExpression at Kotlin line 146");
        let expected_caller = Caller::new(None, "Page".to_owned(), "highlights".to_owned());
        assert_eq!(expected_caller, factory_caller);
        assert_eq!(expected_caller, localized_string_caller);
    }
    fn factory_backing_data_remains_available_to_child_resolver_rss_without_duplicate_execution(&self) {
        let factory_calls = AtomicInteger::new();
        let localized_string_calls = AtomicInteger::new();
        let mut factory_caller: Option<Caller> = None;
        let mut localized_string_caller: Option<Caller> = None;
        todo!("translate CallExpression at Kotlin line 230");
        assert_eq!(1, factory_calls.get());
        assert_eq!(1, localized_string_calls.get());
        let expected_caller = Caller::new(None, "Query".to_owned(), "description".to_owned());
        assert_eq!(expected_caller, factory_caller);
        assert_eq!(expected_caller, localized_string_caller);
    }
    fn caller_survives_a_chain_of_resolver_rss_dependencies(&self) {
        let callers = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 300");
        let expected_caller = Caller::new(None, "Query".to_owned(), "description".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 379"), todo!("translate BinaryExpression at Kotlin line 380"), todo!("translate BinaryExpression at Kotlin line 381")), callers);
    }
    fn factory_field_access_check_failure_is_propagated(&self) {
        todo!("translate CallExpression at Kotlin line 389");
    }
    fn namespace_access_check_failure_prevents_factory_field_execution(&self) {
        let factory_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 444");
        assert_eq!(0, factory_calls.get());
    }
    fn equal_and_distinct_factory_reference_arguments_resolve_independently(&self) -> Inferred { run_equal_and_distinct_factory_references() }
    fn run_equal_and_distinct_factory_references(&self, factory_calls: AtomicInteger) {
        todo!("translate CallExpression at Kotlin line 504");
    }
    fn factory_function_alongside_node_reference(&self) {
        todo!("translate CallExpression at Kotlin line 562");
    }
    fn root_field_reference_nested_inside_resolver_response(&self) {
        todo!("translate CallExpression at Kotlin line 628");
    }
    fn nested_root_field_reference_failure_preserves_sibling_fields(&self) {
        todo!("translate CallExpression at Kotlin line 683");
    }
    fn concurrent_root_field_references_with_one_failure_and_one_success(&self) {
        todo!("translate CallExpression at Kotlin line 739");
    }
    fn factory_function_returns_data_with_explicit_null_fields(&self) {
        todo!("translate CallExpression at Kotlin line 813");
    }
    fn operation_variables_in_directives_and_field_args_are_forwarded_through_root_field_reference(&self) {
        todo!("translate CallExpression at Kotlin line 859");
    }
    fn include_directive_variable_excludes_field_through_root_field_reference(&self) {
        todo!("translate CallExpression at Kotlin line 924");
    }
    fn root_field_reference_args_do_not_collide_with_operation_variables(&self) {
        todo!("translate CallExpression at Kotlin line 972");
    }
    fn query_selections_with_variable_referencing_root_field_reference(&self) {
        todo!("translate CallExpression at Kotlin line 1038");
    }
    fn factory_returns_a_node_reference(&self) {
        todo!("translate CallExpression at Kotlin line 1110");
    }
    fn node_resolver_returns_a_root_field_reference(&self) {
        todo!("translate CallExpression at Kotlin line 1161");
    }
    fn factory_returns_a_root_field_reference(&self) {
        todo!("translate CallExpression at Kotlin line 1209");
    }
    fn factory_resolver_reads_object_and_query_selection_sets(&self) {
        todo!("translate CallExpression at Kotlin line 1270");
    }
    fn root_field_reference_resolves_to_null(&self) {
        todo!("translate CallExpression at Kotlin line 1333");
    }
    fn root_field_reference_to_non_null_field_resolves_to_null_propagates_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 1385");
    }
}
