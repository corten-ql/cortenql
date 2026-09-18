// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/StandardViaductModule.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::checker_executor_factory_creator::CheckerExecutorFactoryCreator;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_api::no_op_checker_executor_factory_impl::NoOpCheckerExecutorFactoryImpl;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_engine_runtime::tenant_name_resolver::TenantNameResolver;
use vd_engine_runtime::executable_fragment_parser::ExecutableFragmentParser;
use vd_engine_runtime::viaduct_executable_fragment_parser::ViaductExecutableFragmentParser;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;

// Kotlin line 27
pub struct StandardViaductModule {
    module_bootstrap_configuration: ModuleBootstrapConfiguration,
    engine_configuration: EngineConfiguration,
    tenant_name_resolver: TenantNameResolver,
    checker_executor_factory: Option<CheckerExecutorFactory>,
    checker_executor_factory_creator: Option<CheckerExecutorFactoryCreator>,
    document_provider_factory: Option<DocumentProviderFactory>,
    proxy_resolver_factory: Option<ProxyResolverFactory>,
    lenient_resolver_validation: bool,
}

impl StandardViaductModule {
    pub fn new(module_bootstrap_configuration: ModuleBootstrapConfiguration, engine_configuration: EngineConfiguration, tenant_name_resolver: TenantNameResolver, checker_executor_factory: Option<CheckerExecutorFactory>, checker_executor_factory_creator: Option<CheckerExecutorFactoryCreator>, document_provider_factory: Option<DocumentProviderFactory>, proxy_resolver_factory: Option<ProxyResolverFactory>, lenient_resolver_validation: bool) -> Self {
        Self { module_bootstrap_configuration, engine_configuration, tenant_name_resolver, checker_executor_factory, checker_executor_factory_creator, document_provider_factory, proxy_resolver_factory, lenient_resolver_validation }
    }

    pub fn configure(&self) {
        bind(todo!("translate ClassLiteralExpression at Kotlin line 38").java).in_(todo!("translate ClassLiteralExpression at Kotlin line 39").java);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 41").java).to(todo!("translate ClassLiteralExpression at Kotlin line 42").java).in_(todo!("translate ClassLiteralExpression at Kotlin line 43").java);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 45").java).to_instance(self.engine_configuration);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 46").java).to_instance(self.engine_configuration.coroutine_interop);
// REVIEW excluded engine selector:         bind(todo!("translate ClassLiteralExpression at Kotlin line 47").java).to_instance(self.engine_configuration.flag_manager);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 48").java).to_instance(self.engine_configuration.data_fetcher_exception_handler);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 49").java).to_instance(self.engine_configuration.resolver_error_reporter);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 50").java).to_instance(self.engine_configuration.resolver_error_builder);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 51").java).to_instance(self.module_bootstrap_configuration);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 52").java).to_instance(self.tenant_name_resolver);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 53").java).to_instance(self.engine_configuration.resolver_instrumentation);
        let resolved_document_provider_factory = self.document_provider_factory.unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 56"));
        bind(todo!("translate ClassLiteralExpression at Kotlin line 57").java).to_instance(resolved_document_provider_factory);
        let resolved_checker_executor_factory_creator = self.checker_executor_factory_creator.unwrap_or_else(|| todo!("translate CallExpression at Kotlin line 60"));
        bind(todo!("translate ClassLiteralExpression at Kotlin line 63").java).to_instance(resolved_checker_executor_factory_creator);
        bind(todo!("translate ClassLiteralExpression at Kotlin line 65").java).to_instance(self.proxy_resolver_factory.unwrap_or_else(|| ProxyResolverFactory::no_op));
        bind_constant().annotated_with(Names::named("lenientResolverValidation".to_owned())).to(self.lenient_resolver_validation);
    }

    pub fn provide_schema_factory(&self, coroutine_interop: CoroutineInterop) -> SchemaFactory {
        return SchemaFactory::new(coroutine_interop);
    }

    pub fn provides_meter_registry(&self) -> Option<MeterRegistry> {
        return self.engine_configuration.meter_registry;
    }

    pub fn provides_instrumentation(&self) -> Option<Instrumentation> {
        return self.engine_configuration.additional_instrumentation;
    }
}
