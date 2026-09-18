// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedFieldResolverDispatcher.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::viaduct_resolver_instrumentation::ResolverFunction;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;

// Kotlin line 17
pub struct InstrumentedFieldResolverDispatcher {
    pub dispatcher: FieldResolverDispatcher,
    pub instrumentation: ViaductResolverInstrumentation,
    pub coordinate: Option<Coordinate>,
    pub object_selection_set: Inferred,
    pub query_selection_set: Inferred,
    pub is_selective: Inferred,
    pub variable_definitions: Inferred,
    pub has_required_selection_sets: Inferred,
    pub resolver_metadata: Inferred,
}

impl InstrumentedFieldResolverDispatcher {
    pub fn new(dispatcher: FieldResolverDispatcher, instrumentation: ViaductResolverInstrumentation, coordinate: Option<Coordinate>) -> Self {
        Self { dispatcher, instrumentation, coordinate, object_selection_set: todo!("derive property at Kotlin line 29"), query_selection_set: todo!("derive property at Kotlin line 30"), is_selective: todo!("derive property at Kotlin line 31"), variable_definitions: todo!("derive property at Kotlin line 32"), has_required_selection_sets: todo!("derive property at Kotlin line 33"), resolver_metadata: todo!("derive property at Kotlin line 34") }
    }

    pub async fn resolve(&self, arguments: HashMap<String, Option<KotlinAny>>, object_value_factory: EngineObjectDataFactory, query_value_factory: EngineObjectDataFactory, selections: Option<EngineSelectionSet>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> Option<KotlinAny> {
        let create_state_parameter = ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new();
        let state = self.instrumentation.create_instrumentation_state(create_state_parameter);
        let resolver_execute_param = ViaductResolverInstrumentation::InstrumentExecuteResolverParameters::new(self.dispatcher.resolver_metadata, self.coordinate, todo!("translate SafeQualifiedExpression at Kotlin line 50"));
        let resolver_instrumentation_context = ResolverInstrumentationContext::new(self.instrumentation, state);
        let instrumented_object_factory = todo!("translate CallExpression at Kotlin line 55");
        let instrumented_query_factory = todo!("translate CallExpression at Kotlin line 59");
        let impl_with_attribution = context.copy(FpKit::todo!("translate CallExpression at Kotlin line 65"));
        let instrumented_context = InstrumentedEngineExecutionContext::new(impl_with_attribution, self.instrumentation, state);
        return self.instrumentation.instrument_resolver_execution(todo!("translate CallExpression at Kotlin line 72"), resolver_execute_param, state).resolve();
    }
}
