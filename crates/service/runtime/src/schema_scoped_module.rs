// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/SchemaScopedModule.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_wiring::engine_factory::EngineFactory;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::checker_executor_factory_creator::CheckerExecutorFactoryCreator;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_engine_runtime::dispatcher_registry::DispatcherRegistry;
use vd_engine_runtime::required_selection_set_registry::RequiredSelectionSetRegistry;
use vd_engine_runtime::query_plan_factory::QueryPlanFactory;
use vd_engine_runtime::tenant_name_resolver::TenantNameResolver;
use vd_engine_runtime::executor_validator::ExecutorValidator;
use vd_engine_runtime::missing_resolver_validator::MissingResolverValidationCtx;
use vd_engine_runtime::missing_resolver_validator::MissingResolverValidator;
use vd_engine_runtime::dispatcher_registry_factory::StandardDispatcherRegistryFactory;
use vd_engine_runtime::validator::Validator;
use crate::built_in_module_config_sources::builtin_module_config_sources;
use vd_shared_utils::logger_property::logger;

// Kotlin line 31
pub struct SchemaScopedModule {
    schema_config: SchemaConfiguration,
    existing_registry: Option<EngineRegistry>,
}

impl SchemaScopedModule {
    pub fn new(schema_config: SchemaConfiguration, existing_registry: Option<EngineRegistry>) -> Self {
        Self { schema_config, existing_registry }
    }

    pub fn configure(&self) {
        bind(todo!("translate ClassLiteralExpression at Kotlin line 40").java).to_instance(self.schema_config);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 42").java).to(todo!("translate ClassLiteralExpression at Kotlin line 42").java);
        install(SchemaRegistryModule::new(self.existing_registry));
    }

    pub fn provides_executor_validator(&self, schema: EngineSchema) -> ExecutorValidator {
        return ExecutorValidator::new(schema);
    }

    pub fn provides_checker_executor_factory(&self, schema: EngineSchema, creator: CheckerExecutorFactoryCreator) -> CheckerExecutorFactory {
        return creator.create(schema);
    }

// REVIEW excluded engine selector:     pub fn provides_dispatcher_registry(&self, validator: ExecutorValidator, checker_executor_factory: CheckerExecutorFactory, schema: EngineSchema, module_bootstrap_configuration: ModuleBootstrapConfiguration, proxy_resolver_factory: ProxyResolverFactory, resolver_instrumentation: ViaductResolverInstrumentation, flag_manager: FlagManager, lenient_resolver_validation: bool) -> DispatcherRegistry {
        log.info("Creating DispatcherRegistry for Viaduct Modern".to_owned());
        let start_time = System::current_time_millis();
        let missing_resolver_validator: Validator<MissingResolverValidationCtx> = if lenient_resolver_validation {
            Validator::unvalidated;
        } else {
            MissingResolverValidator::new(schema);
        };
// REVIEW excluded engine selector:         let dispatcher_registry = StandardDispatcherRegistryFactory::new(module_bootstrap_configuration.module_config_sources, module_bootstrap_configuration.tenant_module_injector_factory, validator, checker_executor_factory, todo!("translate LambdaExpression at Kotlin line 146"), module_bootstrap_configuration.grt_package_prefix, resolver_instrumentation, proxy_resolver_factory, missing_resolver_validator, flag_manager)::create(schema);
        let elapsed_time = System::current_time_millis() - start_time;
        log.info("Created DispatcherRegistry for Viaduct Modern after [{}] ms".to_owned(), elapsed_time);
        return dispatcher_registry;
    }

    pub fn provides_query_plan_factory(&self, config: EngineConfiguration) -> QueryPlanFactory {
        return QueryPlanFactory::Cached::new(config.meter_registry);
    }

    pub fn provides_engine_factory(&self, full_schema: FullSchema, config: EngineConfiguration, dispatcher_registry: DispatcherRegistry, tenant_name_resolver: TenantNameResolver, query_plan_factory: QueryPlanFactory) -> EngineFactory {
        return EngineFactory::new(full_schema, config.copy(tenant_name_resolver), dispatcher_registry, query_plan_factory);
    }
}

pub struct SchemaScopedModule_Companion {
    log: Inferred,
}

impl SchemaScopedModule_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 36") }
    }
}

pub struct SchemaScopedModule_SchemaRegistryModule {
    existing_registry: Option<EngineRegistry>,
}

impl SchemaScopedModule_SchemaRegistryModule {
    pub fn new(existing_registry: Option<EngineRegistry>) -> Self {
        Self { existing_registry }
    }

    pub fn configure(&self) {

    }

    pub fn provides_base_engine_registry(&self, factory: Factory, config: SchemaConfiguration) -> EngineRegistry {
        return todo!("translate WhenExpression at Kotlin line 64");
    }

    pub fn provides_full_schema(&self, engine_registry: EngineRegistry) -> FullSchema {
        return engine_registry.get_full_schema();
    }

    pub fn provides_full_viaduct_schema(&self, full_schema: FullSchema) -> EngineSchema {
        return full_schema;
    }

    pub fn provides_engine_registry(&self, registry: EngineRegistry, engine_factory: EngineFactory) -> EngineRegistry {
        registry.set_engine_factory(engine_factory);
        return registry;
    }
}

pub struct SchemaScopedModule_SchemaRegistryModule_BaseRegistry {

}

impl SchemaScopedModule_SchemaRegistryModule_BaseRegistry {
    pub fn new() -> Self {
        Self {  }
    }
}
