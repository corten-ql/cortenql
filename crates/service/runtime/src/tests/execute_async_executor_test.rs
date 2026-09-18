// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/ExecuteAsyncExecutorTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 14
pub struct ExecuteAsyncExecutorTest {

}

impl ExecuteAsyncExecutorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn execute_async_runs_the_operation_on_the_supplied_executor(&self) {
        let sdl = "extend type Query { result: String }".to_owned();
        let module = todo!("translate CallExpression at Kotlin line 18");
        let subject = StandardViaduct::Builder::new()::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry))::with_executor_registry_config_sources(vec![module.to_module_config_source()])::with_schema_configuration(SchemaConfiguration::from_sdl(sdl))::build();
        let executor_thread_name = "viaduct-executor-e2e-thread".to_owned();
        let executor = Executors::todo!("translate CallExpression at Kotlin line 32");
        todo!("translate TryExpression at Kotlin line 33");
    }
}
