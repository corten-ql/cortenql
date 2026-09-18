// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedNodeResolverDispatcherTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::node_resolver_dispatcher::NodeResolverDispatcher;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 27
pub struct InstrumentedNodeResolverDispatcherTest {
    default_context: EngineExecutionContextImpl,
}

impl InstrumentedNodeResolverDispatcherTest {
    pub fn new() -> Self {
        Self { default_context: todo!("derive property at Kotlin line 29") }
    }

    pub fn resolve_passes_instrumentation_and_its_state_separately_from_the_execution_context(&self) { todo!("translate CallExpression at Kotlin line 34") }

    pub fn resolve_calls_instrumentation_during_execution(&self) { todo!("translate CallExpression at Kotlin line 54") }

    pub fn resolve_calls_instrumentation_with_error_on_exception(&self) { todo!("translate CallExpression at Kotlin line 80") }

    pub fn resolve_propagates_instrumentation_exceptions_during_execution(&self) { todo!("translate CallExpression at Kotlin line 108") }

    pub fn resolve_stamps_resolver_attribution_on_context_passed_to_dispatcher(&self) { todo!("translate CallExpression at Kotlin line 126") }

    pub fn resolve_wraps_context_in_instrumented_engine_execution_context(&self) { todo!("translate CallExpression at Kotlin line 152") }

    pub fn resolve_wraps_context_in_instrumented_engine_execution_context_even_for_default_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 172") }
}
