// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedFieldResolverDispatcherTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 32
pub struct InstrumentedFieldResolverDispatcherTest {
    stub_object_factory: EngineObjectDataFactory,
    stub_query_factory: EngineObjectDataFactory,
    default_context: EngineExecutionContextImpl,
}

impl InstrumentedFieldResolverDispatcherTest {
    pub fn new() -> Self {
        Self { stub_object_factory: todo!("translate CallExpression at Kotlin line 34"), stub_query_factory: todo!("translate CallExpression at Kotlin line 35"), default_context: todo!("derive property at Kotlin line 37") }
    }

    pub fn resolve_passes_instrumentation_and_its_state_separately_from_the_execution_context(&self) { todo!("translate CallExpression at Kotlin line 42") }

    pub fn resolve_calls_instrumentation_during_execution(&self) { todo!("translate CallExpression at Kotlin line 62") }

    pub fn resolve_passes_field_coordinate_to_instrumentation_parameters(&self) { todo!("translate CallExpression at Kotlin line 93") }

    pub fn resolve_passes_null_field_coordinate_when_no_coordinate_is_provided(&self) { todo!("translate CallExpression at Kotlin line 115") }

    pub fn resolve_calls_instrumentation_with_error_on_exception(&self) { todo!("translate CallExpression at Kotlin line 135") }

    pub fn resolve_propagates_instrumentation_exceptions_during_execution(&self) { todo!("translate CallExpression at Kotlin line 169") }

    pub fn resolve_stamps_resolver_attribution_on_context_passed_to_dispatcher(&self) { todo!("translate CallExpression at Kotlin line 193") }

    pub fn resolve_wraps_context_in_instrumented_engine_execution_context(&self) { todo!("translate CallExpression at Kotlin line 226") }

    pub fn resolve_wraps_context_in_instrumented_engine_execution_context_even_for_default_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 248") }

    pub fn resolve_passes_execution_path_from_data_fetching_environment_to_instrumentation_parameters(&self) { todo!("translate CallExpression at Kotlin line 269") }

    pub fn resolve_passes_null_execution_path_when_data_fetching_environment_is_not_set(&self) { todo!("translate CallExpression at Kotlin line 297") }

    pub fn sync_getter_is_wrapped_with_instrumented_engine_object_data_sync(&self) { todo!("translate CallExpression at Kotlin line 318") }

    pub fn sync_getter_is_wrapped_with_instrumented_engine_object_data_sync_even_for_default_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 340") }
}
