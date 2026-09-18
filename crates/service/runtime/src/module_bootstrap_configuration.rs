// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/ModuleBootstrapConfiguration.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleBootstrapConfiguration {
    pub module_config_sources: Vec<ModuleConfigSource>,
    pub tenant_module_injector_factory: Option<TenantModuleInjectorFactory>,
    pub grt_package_prefix: Option<String>,
    pub default_query_node_resolvers_enabled: bool,
}

impl ModuleBootstrapConfiguration {
    pub fn new(module_config_sources: Vec<ModuleConfigSource>, tenant_module_injector_factory: Option<TenantModuleInjectorFactory>, grt_package_prefix: Option<String>, default_query_node_resolvers_enabled: bool) -> Self {
        Self { module_config_sources, tenant_module_injector_factory, grt_package_prefix, default_query_node_resolvers_enabled }
    }
}
