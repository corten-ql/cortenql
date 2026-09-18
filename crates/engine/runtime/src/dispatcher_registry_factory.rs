// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/DispatcherRegistryFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_engine_api::tenant_module_exception::TenantModuleException;
use crate::checker_dispatcher::CheckerDispatcher;
use crate::checker_dispatcher_impl::CheckerDispatcherImpl;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use crate::field_resolver_dispatcher_impl::FieldResolverDispatcherImpl;
use crate::node_resolver_dispatcher::NodeResolverDispatcher;
use crate::node_resolver_dispatcher_impl::NodeResolverDispatcherImpl;
use crate::instrumented_checker_dispatcher::InstrumentedCheckerDispatcher;
use crate::instrumented_node_resolver_dispatcher::InstrumentedNodeResolverDispatcher;
use crate::validator::Validator;
use vd_service_api::tenant_module_injector_factory::NaiveTenantModuleInjectorFactory;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 33
pub trait DispatcherRegistryFactory {
    fn create(&self, schema: EngineSchema) -> DispatcherRegistry;
}

// Kotlin line 39
pub struct AbstractDispatcherRegistryFactory {
    validator: Validator<ExecutorValidatorContext>,
    checker_executor_factory: CheckerExecutorFactory,
    resolver_instrumentation: ViaductResolverInstrumentation,
    proxy_resolver_factory: ProxyResolverFactory,
    missing_resolver_validator: Validator<MissingResolverValidationCtx>,
// REVIEW excluded engine selector:     flag_manager: FlagManager,
}

impl AbstractDispatcherRegistryFactory {
// REVIEW excluded engine selector:     pub fn new(validator: Validator<ExecutorValidatorContext>, checker_executor_factory: CheckerExecutorFactory, resolver_instrumentation: ViaductResolverInstrumentation, proxy_resolver_factory: ProxyResolverFactory, missing_resolver_validator: Validator<MissingResolverValidationCtx>, flag_manager: FlagManager) -> Self {
// REVIEW excluded engine selector:         Self { validator, checker_executor_factory, resolver_instrumentation, proxy_resolver_factory, missing_resolver_validator, flag_manager }
    }

    pub async fn module_resolvers(&self) -> Vec<ModuleResolvers> { todo!("missing body at Kotlin line 52") }

    pub async fn builtin_module_resolvers(&self) -> Vec<ModuleResolvers> { vec![] }

    pub fn create(&self, schema: EngineSchema) -> DispatcherRegistry {
        let field_resolver_dispatchers = HashMap::new();
        let node_resolver_dispatchers = HashMap::new();
        let field_checker_dispatchers = HashMap::new();
        let type_checker_dispatchers = HashMap::new();
        let field_resolver_executors_to_validate = HashMap::new();
        let node_resolver_executors_to_validate = HashMap::new();
        let field_checker_executors_to_validate = HashMap::new();
        let type_checker_executors_to_validate = HashMap::new();
        let field_resolver_origins = HashMap::new();
        let node_resolver_origins = HashMap::new();
        let module_resolvers = todo!("translate CallExpression at Kotlin line 71");
        todo!("translate ForExpression at Kotlin line 75");
        schema.schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 123");
        let dispatcher_registry = DispatcherRegistry::Impl::new(field_resolver_dispatchers.to_map(), node_resolver_dispatchers.to_map(), field_checker_dispatchers.to_map(), type_checker_dispatchers.to_map());
        self.validator.validate(ExecutorValidatorContext::new(field_resolver_executors_to_validate, node_resolver_executors_to_validate, field_checker_executors_to_validate, type_checker_executors_to_validate, dispatcher_registry));
        self.missing_resolver_validator.validate(MissingResolverValidationCtx::new(dispatcher_registry));
        return dispatcher_registry;
    }

    fn record_resolver_origin<K>(&self, origins: HashMap<K, String>, key: K, description: String, origin: String, builtin: bool) {
        let previous = origins.put_if_absent(key, origin);
        todo!("translate CallExpression at Kotlin line 187");
    }
}

pub struct AbstractDispatcherRegistryFactory_Companion {

}

impl AbstractDispatcherRegistryFactory_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn log(&self) -> Inferred { get_logger(todo!("translate ClassLiteralExpression at Kotlin line 49").java.name.substring_before(format!("\{}", companion))) }
}

// Kotlin line 197
pub struct StandardDispatcherRegistryFactory {
    module_config_sources: Vec<ModuleConfigSource>,
    tenant_module_injector_factory: Option<TenantModuleInjectorFactory>,
    pub validator: Validator<ExecutorValidatorContext>,
    pub checker_executor_factory: CheckerExecutorFactory,
    builtin_module_config_sources_provider: Box<dyn Fn() -> Vec<ModuleConfigSource>>,
    grt_package_prefix: Option<String>,
    pub resolver_instrumentation: ViaductResolverInstrumentation,
    pub proxy_resolver_factory: ProxyResolverFactory,
    pub missing_resolver_validator: Validator<MissingResolverValidationCtx>,
// REVIEW excluded engine selector:     pub flag_manager: FlagManager,
}

impl StandardDispatcherRegistryFactory {
// REVIEW excluded engine selector:     pub fn new(module_config_sources: Vec<ModuleConfigSource>, tenant_module_injector_factory: Option<TenantModuleInjectorFactory>, validator: Validator<ExecutorValidatorContext>, checker_executor_factory: CheckerExecutorFactory, builtin_module_config_sources_provider: Box<dyn Fn() -> Vec<ModuleConfigSource>>, grt_package_prefix: Option<String>, resolver_instrumentation: ViaductResolverInstrumentation, proxy_resolver_factory: ProxyResolverFactory, missing_resolver_validator: Validator<MissingResolverValidationCtx>, flag_manager: FlagManager) -> Self {
// REVIEW excluded engine selector:         Self { module_config_sources, tenant_module_injector_factory, validator, checker_executor_factory, builtin_module_config_sources_provider, grt_package_prefix, resolver_instrumentation, proxy_resolver_factory, missing_resolver_validator, flag_manager }
    }

    pub async fn module_resolvers(&self) -> Vec<ModuleResolvers> { ModuleConfigBootstrapper::new(self.tenant_module_injector_factory, self.grt_package_prefix)::bootstrap(self.module_config_sources) }

    pub async fn builtin_module_resolvers(&self) -> Vec<ModuleResolvers> { ModuleConfigBootstrapper::new(NaiveTenantModuleInjectorFactory, self.grt_package_prefix)::bootstrap(builtin_module_config_sources_provider()) }
}
