// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/mocks/EngineTestModule.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_shared_bootstrap::execution_registry::SelectionsBlockConfig;
use crate::coordinate::Coordinate;
use crate::engine_schema::EngineSchema;
use crate::required_selection_set::RequiredSelectionSet;
use crate::module_config_source::ModuleConfigSource;
use crate::checker_executor::CheckerExecutor;
use crate::field_resolver_executor::FieldResolverExecutor;
use crate::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::input_stream_source::InputStreamSource;

// Kotlin line 21
pub struct EngineTestModule {
    pub full_schema: EngineSchema,
    pub field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>,
    pub node_resolver_executors: Vec<(String, NodeResolverExecutor)>,
    pub checker_executors: HashMap<Coordinate, CheckerExecutor>,
    pub type_checker_executors: HashMap<String, CheckerExecutor>,
    pub mock_executor_registry: Inferred,
}

impl EngineTestModule {
    pub fn new(full_schema: EngineSchema, field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>, node_resolver_executors: Vec<(String, NodeResolverExecutor)>, checker_executors: HashMap<Coordinate, CheckerExecutor>, type_checker_executors: HashMap<String, CheckerExecutor>) -> Self {
        Self { full_schema, field_resolver_executors, node_resolver_executors, checker_executors, type_checker_executors, mock_executor_registry: MockExecutorRegistry::new(field_resolver_executors, node_resolver_executors) }
    }

    pub fn build_execution_registry_config_file(&self, tenant_name: String) -> ExecutionRegistryConfigFile {
        let field_entries = self.field_resolver_executors.todo!("translate CallExpression at Kotlin line 45");
        let node_entries = self.node_resolver_executors.todo!("translate CallExpression at Kotlin line 58");
        return ExecutionRegistryConfigFile::new("1".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 70").java.name, tenant_name, "mock".to_owned(), field_entries, node_entries);
    }

    pub fn to_module_config_source(&self, tenant_name: String) -> ModuleConfigSource { ModuleConfigSource::from(InputStreamSource::from_string(ExecutionRegistryConfigFile::to_json(build_execution_registry_config_file(tenant_name)), tenant_name)) }

    fn to_selections_block_config(&self) -> Inferred { SelectionsBlockConfig::new(todo!("translate StringTemplateExpression at Kotlin line 88")) }

    fn require_field_in_schema(&self, coord: Coordinate) {
        let object_type = todo!("translate CallExpression at Kotlin line 92");
        todo!("translate CallExpression at Kotlin line 95");
    }

    fn require_node_in_schema(&self, type_name: String) {
        let object_type = todo!("translate CallExpression at Kotlin line 101");
        todo!("translate CallExpression at Kotlin line 104");
        todo!("translate CallExpression at Kotlin line 107");
    }
}

pub struct EngineTestModule_Companion {
    pub default_tenant_name: String,
}

impl EngineTestModule_Companion {
    pub fn new() -> Self {
        Self { default_tenant_name: "viaduct/engine/api/mocks".to_owned() }
    }

    pub fn invoke(&self, schema_sdl: String, block: Inferred) -> EngineTestModule { invoke(create_schema_with_wiring(schema_sdl), block) }

    pub fn invoke(&self, schema_with_wiring: EngineSchema, block: Inferred) -> EngineTestModule { MockTenantModuleDSL::new(schema_with_wiring, Unit)::apply(block)::create_engine_test_module() }
}
