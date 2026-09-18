// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/CoroutineContextPropagationTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 19
pub struct CoroutineContextPropagationTest {

}

impl CoroutineContextPropagationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn coroutine_context_is_propagated_to_resolver_functions(&self, engine2_enabled: bool, reactive: bool) {
        let sdl = "extend type Query { result: Int }".to_owned();
        let module = todo!("translate CallExpression at Kotlin line 33");
        let subject = StandardViaduct::Builder::new()::with_flag_manager(MockFlagManager::for_engine(engine2_enabled))::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry))::with_executor_registry_config_sources(vec![module.to_module_config_source()])::with_schema_configuration(SchemaConfiguration::from_sdl(sdl))::build();
        todo!("translate CallExpression at Kotlin line 48");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoroutineContextPropagationTest_TestContext {
    pub bar: Option<i32>,
    pub key: Key<KotlinAny>,
}

impl CoroutineContextPropagationTest_TestContext {
    pub fn new(bar: Option<i32>) -> Self {
        Self { bar, key: Key }
    }
}

pub struct CoroutineContextPropagationTest_TestContext_Key {

}

impl CoroutineContextPropagationTest_TestContext_Key {
    pub fn new() -> Self {
        Self {  }
    }
}
