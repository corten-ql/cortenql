// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/ModuleConfigBootstrapper.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::InjectionStrategy;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 13
pub struct ModuleConfigBootstrapper {
    tenant_module_injector_factory: Option<TenantModuleInjectorFactory>,
    grt_package_prefix: Option<String>,
}

impl ModuleConfigBootstrapper {
    pub fn new(tenant_module_injector_factory: Option<TenantModuleInjectorFactory>, grt_package_prefix: Option<String>) -> Self {
        Self { tenant_module_injector_factory, grt_package_prefix }
    }

    pub async fn bootstrap(&self, module_config_sources: Vec<ModuleConfigSource>) -> Vec<ModuleResolvers> {
        ModuleConfigSource::require_unique_keys(module_config_sources);
        let parsed_registries = todo!("translate CallExpression at Kotlin line 50");
        let service_registries = parsed_registries.todo!("translate CallExpression at Kotlin line 64");
        let code_injectors_by_tenant = LinkedHashMap::new();
        service_registries.todo!("translate CallExpression at Kotlin line 67").todo!("translate CallExpression at Kotlin line 67");
        todo!("translate SafeQualifiedExpression at Kotlin line 77");
        return todo!("translate CallExpression at Kotlin line 79");
    }

    fn bootstrap_class_for(&self, tenant_name: String, tenant_registries: Vec<ParsedRegistry>) -> Option<Class<KotlinAny>> {
        let distinct_bootstrap_classes = tenant_registries.todo!("translate CallExpression at Kotlin line 106").distinct();
        todo!("translate CallExpression at Kotlin line 107");
        return distinct_bootstrap_classes.single_or_null();
    }

    fn instantiate_executor_factory(&self, fqn: String, registry: ExecutionRegistryConfigFile, code_injector: CodeInjector) -> ExecutorFactory {
        let clazz = Class::for_name(fqn);
        todo!("translate AnnotatedExpression at Kotlin line 120");
    }
}

// Kotlin line 141
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedRegistry {
    pub source: ModuleConfigSource,
    pub registry: ExecutionRegistryConfigFile,
    pub bootstrap_class: Option<Class<KotlinAny>>,
}

impl ParsedRegistry {
    pub fn new(source: ModuleConfigSource, registry: ExecutionRegistryConfigFile, bootstrap_class: Option<Class<KotlinAny>>) -> Self {
        Self { source, registry, bootstrap_class }
    }
}
