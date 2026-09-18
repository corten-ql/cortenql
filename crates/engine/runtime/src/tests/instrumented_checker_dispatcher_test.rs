// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedCheckerDispatcherTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::checker_executor::CheckerExecutor;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::resolver_variable_definitions::ResolverVariableDefinitions;

// Kotlin line 23
pub struct InstrumentedCheckerDispatcherTest {
    test_graph_ql_object_type: Inferred,
}

impl InstrumentedCheckerDispatcherTest {
    pub fn new() -> Self {
        Self { test_graph_ql_object_type: GraphQLObjectType::new_object()::name("TestType".to_owned())::build() }
    }

    pub fn executor_delegates_to_underlying_dispatcher_executor(&self) {
        let mock_executor: CheckerExecutor = mockk();
        let variable_definitions = map_of(todo!("translate BinaryExpression at Kotlin line 29"));
        let dispatcher = todo!("translate ObjectLiteralExpression at Kotlin line 30");
        let test_class = InstrumentedCheckerDispatcher::new(dispatcher, RecordingResolverInstrumentation::new());
        assert_same(mock_executor, test_class.executor);
        assert_same(variable_definitions, test_class.variable_definitions);
    }

    pub fn execute_materializes_checker_data_with_resolver_instrumentation_and_wraps_sync_data_for_reads(&self) { todo!("translate CallExpression at Kotlin line 51") }
}
