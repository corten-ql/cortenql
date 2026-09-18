// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/TestEngineFixtures.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mock_executors::MockExecutorCodeInjector;

// Kotlin line 9
pub fn with_null_query_resolvers(receiver: Builder, config: SchemaConfiguration) -> Builder {
    let schema = require_not_null(config.full_schema_config).build(SchemaFactory::new());
    let module = todo!("translate CallExpression at Kotlin line 12");
    return with_tenant_module_injector_factory(MockExecutorCodeInjector::new(module.mock_executor_registry)).with_executor_registry_config_sources(vec![module.to_module_config_source()]);
}
