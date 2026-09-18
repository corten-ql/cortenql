// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedEngineExecutionContextTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 21
pub struct InstrumentedEngineExecutionContextTest {

}

impl InstrumentedEngineExecutionContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn default_impl(&self) -> EngineExecutionContextImpl { ContextMocks::new()::engine_execution_context_impl }

    pub fn resolve_selection_set_wraps_returned_engine_object_data_sync_in_instrumented_engine_object_data_sync(&self) { todo!("translate CallExpression at Kotlin line 27") }

    pub fn resolve_selection_set_passes_the_same_instrumentation_and_state_to_the_wrapper(&self) { todo!("translate CallExpression at Kotlin line 49") }

    pub fn resolve_selection_set_forwards_selection_set_options_and_instrumentation_context_to_impl(&self) { todo!("translate CallExpression at Kotlin line 74") }

    pub fn impl_property_exposes_the_underlying_engine_execution_context_impl(&self) {
        let impl_ = default_impl();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        let test_class = InstrumentedEngineExecutionContext::new(impl_, instrumentation, state);
        assert_same(impl_, test_class.impl_);
    }
}
