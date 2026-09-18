// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CoroutineContextTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;
use vd_service_api::viaduct::Viaduct;
use vd_service_runtime::document_provider_factory::DocumentProviderFactory;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;

// Kotlin line 14
pub struct CoroutineContextTest {

}

impl CoroutineContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_viaduct(&self, schema_sdl: String, resolve_field: Box<dyn Fn() -> String>, document_provider: PreparsedDocumentProvider) -> Viaduct {
        let module = todo!("translate CallExpression at Kotlin line 20");
// REVIEW excluded engine selector:         return StandardViaduct::Builder::new()::with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry))::with_executor_registry_config_sources(vec![module.to_module_config_source()])::with_schema_configuration(SchemaConfiguration::from_sdl(schema_sdl))::with_document_provider_factory(todo!("translate CallExpression at Kotlin line 31"))::with_flag_manager(FlagManager::disabled)::build();
    }
}
