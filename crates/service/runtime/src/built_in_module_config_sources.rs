// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/builtinresolvers/BuiltInModuleConfigSources.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::module_config_factory::ModuleConfigFactory;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_service_api::input_stream_source::InputStreamSource;

// Kotlin line 10
pub fn builtin_module_config_sources(schema: EngineSchema, default_query_node_resolvers_enabled: bool) -> Vec<ModuleConfigSource> {
    if !default_query_node_resolvers_enabled { return vec![] };
    return vec![QueryNodeModuleConfigFactory::new(schema), NamespaceTypeModuleConfigFactory::new(schema)].map_not_null(todo!("translate CallableReferenceExpression at Kotlin line 29"));
}

// Kotlin line 32
pub fn builtin_field_entry(type_name: String, field_name: String, attribution: String) -> FieldEntryConfig { FieldEntryConfig::new(type_name, field_name, false, false, attribution, HashMap::new()) }

// Kotlin line 50
pub fn build_builtin_module_config_source(tenant_name: String, api_name: String, executor_factory_name: String, fields: Vec<FieldEntryConfig>) -> ModuleConfigSource {
    let config = ExecutionRegistryConfigFile::new(executor_factory_name, tenant_name, api_name, fields);
    return ModuleConfigSource::from(InputStreamSource::from_string(ExecutionRegistryConfigFile::to_json(config), tenant_name));
}
