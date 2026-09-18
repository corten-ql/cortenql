// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedCheckerDispatcher.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::checker_executor::CheckerExecutor;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::engine_object_data_factory::EngineObjectDataFactory;

// Kotlin line 11
pub struct InstrumentedCheckerDispatcher {
    dispatcher: CheckerDispatcher,
    instrumentation: ViaductResolverInstrumentation,
    pub executor: CheckerExecutor,
}

impl InstrumentedCheckerDispatcher {
    pub fn new(dispatcher: CheckerDispatcher, instrumentation: ViaductResolverInstrumentation) -> Self {
        Self { dispatcher, instrumentation, executor: dispatcher.executor }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_factories: HashMap<String, EngineObjectDataFactory>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult {
        let create_state_parameter = ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new();
        let state = self.instrumentation.create_instrumentation_state(create_state_parameter);
        let instrumentation_context = ResolverInstrumentationContext::new(self.instrumentation, state);
        let instrumented_object_data_factories = object_data_factories.todo!("translate CallExpression at Kotlin line 32");
        return self.dispatcher.execute(arguments, instrumented_object_data_factories, context, checker_type);
    }
}
