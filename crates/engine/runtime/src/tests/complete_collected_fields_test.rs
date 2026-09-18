// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CompleteCollectedFieldsTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_resolution_result::FieldResolutionResult;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::value::Value;
use crate::composite_local_context::CompositeLocalContext;

// Kotlin line 23
pub struct CompleteCollectedFieldsTest {
    completer: Inferred,
}

impl CompleteCollectedFieldsTest {
    pub fn new() -> Self {
        Self { completer: FieldCompleter::new(SimpleDataFetcherExceptionHandler::new(), false) }
    }

    pub fn null_lazy_objects_do_not_wait_for_discarded_field_population(&self, resolve_before_completion: bool) { todo!("translate CallExpression at Kotlin line 29") }

    pub fn failed_lazy_objects_do_not_wait_for_discarded_field_population(&self, resolve_before_completion: bool) { todo!("translate CallExpression at Kotlin line 58") }

    pub fn successful_lazy_objects_wait_for_validity_and_field_population(&self, fields_ready_first: bool) { todo!("translate CallExpression at Kotlin line 89") }

    pub fn nondeferred_object_completion_waits_for_field_population_before_reading_its_fields(&self) { todo!("translate CallExpression at Kotlin line 110") }

    pub fn deferred_object_fields_do_not_block_the_initial_completion_on_object_population(&self) { todo!("translate CallExpression at Kotlin line 130") }

    pub fn root_completion_does_not_wait_on_a_population_barrier_for_a_different_selection(&self) { todo!("translate CallExpression at Kotlin line 151") }

    pub fn empty_and_subset_maps_do_not_wait_for_unrelated_fields(&self) { todo!("translate CallExpression at Kotlin line 166") }

    pub fn asynchronous_fields_retain_collection_order_and_aliases(&self) { todo!("translate CallExpression at Kotlin line 188") }

    pub fn nullable_field_errors_keep_sibling_data(&self) { todo!("translate CallExpression at Kotlin line 211") }

    pub fn non_null_failure_propagates_out_of_collected_fields(&self) { todo!("translate CallExpression at Kotlin line 231") }

    fn resolved(&self, value: Option<KotlinAny>) -> Inferred { FieldResolutionResult::new(value, vec![], CompositeLocalContext::empty, HashMap::new(), value) }
}
