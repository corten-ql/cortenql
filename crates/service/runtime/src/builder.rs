use std::sync::Arc;

use log::warn;
use vd_engine_api::checker_executor::{CheckerExecutorFactory, NoOpCheckerExecutorFactory};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::exceptions::GraphQLBuildError;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::proxy_resolver_factory::{NoOpProxyResolverFactory, ProxyResolverFactory};
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_runtime::data_fetcher_exception_handler::{
    DataFetcherExceptionHandler, ViaductDataFetcherExceptionHandler,
};
use vd_engine_runtime::dispatcher::DispatcherRegistry;
use vd_engine_runtime::instrumentation::Instrumentation;
use vd_engine_runtime::mat::MatSettings;
use vd_engine_runtime::query_plan::cached::MeterRegistry;
use vd_engine_runtime::resolver_data_fetcher::TenantNameResolver;
use vd_engine_runtime::tenant_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use vd_engine_runtime::tenant_loading::execution_registry_config_source_collector::{
    from_resources, from_resources_if_present,
};
use vd_engine_runtime::tenant_loading::missing_resolver_validator::{
    MissingResolverValidator, MissingResolversException,
};
use vd_engine_runtime::tenant_loading::module_config_bootstrapper::CodeRegistry;
use vd_engine_runtime::tenant_loading::required_selections_validators::RequiredSelectionsAreInvalid;
use vd_engine_wiring::builtin_resolvers::builtin_modules;
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_wiring::engine_factory::EngineFactory;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::resolver_error_builder::{NoopResolverErrorBuilder, ResolverErrorBuilder};
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_shared_bootstrap::execution_registry::InjectionStrategy;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_utils::class_loader::{ClassLoader, EmbeddedClassLoader};

use crate::document_provider::{CachingPreparsedDocumentProvider, DocumentProviderFactory};
use crate::engine_registry::EngineRegistry;
use crate::schema_configuration::SchemaConfiguration;
use crate::schema_registry::SchemaRegistry;
use crate::standard_viaduct::StandardViaduct;

type CheckerExecutorFactoryCreator =
    Arc<dyn Fn(&EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable> + Send + Sync>;

/// The settings of a service. Upstream reads some of them from a flag manager.
///
/// An application needs at least its resources, and the code that the configs of its modules refer
/// to. The JVM finds both on its class path.
#[derive(Clone)]
pub struct Builder {
    engine_configuration: EngineConfiguration,
    data_fetcher_exception_handler: Option<Arc<dyn DataFetcherExceptionHandler>>,
    resolver_error_builder: Arc<dyn ResolverErrorBuilder>,
    allow_subscriptions: bool,
    resources: Arc<dyn ClassLoader>,
    schema_configuration: SchemaConfiguration,
    document_provider_factory: DocumentProviderFactory,
    code: CodeRegistry,
    tenant_module_injector_factory: Option<Arc<dyn TenantModuleInjectorFactory>>,
    module_config_sources: Option<Vec<ModuleConfigSource>>,
    has_builtin_resolvers: bool,
    checker_executor_factory_creator: CheckerExecutorFactoryCreator,
    proxy_resolver_factory: Arc<dyn ProxyResolverFactory>,
    lenient_resolver_validation: bool,
}
impl Default for Builder {
    fn default() -> Self {
        Self {
            engine_configuration: EngineConfiguration::default(),
            data_fetcher_exception_handler: None,
            resolver_error_builder: Arc::new(NoopResolverErrorBuilder),
            allow_subscriptions: false,
            resources: Arc::new(EmbeddedClassLoader::new()),
            schema_configuration: SchemaConfiguration::default(),
            document_provider_factory: Arc::new(|_, _| Arc::new(CachingPreparsedDocumentProvider::default())),
            code: CodeRegistry::default(),
            tenant_module_injector_factory: None,
            module_config_sources: None,
            has_builtin_resolvers: true,
            checker_executor_factory_creator: Arc::new(|_| Ok(Arc::new(NoOpCheckerExecutorFactory))),
            proxy_resolver_factory: Arc::new(NoOpProxyResolverFactory),
            lenient_resolver_validation: false,
        }
    }
}

impl Builder {
    /// Where the schema files, the configs of the modules and their indexes are. Nothing by default.
    pub fn with_resources(mut self, resources: Arc<dyn ClassLoader>) -> Self {
        self.resources = resources;
        self
    }
    /// The code that the configs of the modules refer to by name.
    pub fn with_code(mut self, code: CodeRegistry) -> Self {
        self.code = code;
        self
    }
    /// By default the schema is read from the resources, and clients can use the base schema.
    pub fn with_schema_configuration(mut self, schema_configuration: SchemaConfiguration) -> Self {
        self.schema_configuration = schema_configuration;
        self
    }
    /// Called once at startup for each tenant whose config asks for an injector of the service.
    /// Without it, only modules that need no such injector are loaded from the resources.
    pub fn with_tenant_module_injector_factory(mut self, factory: Arc<dyn TenantModuleInjectorFactory>) -> Self {
        self.tenant_module_injector_factory = Some(factory);
        self
    }
    /// Uses these modules and not those in the resources.
    pub fn with_module_config_sources(mut self, sources: Vec<ModuleConfigSource>) -> Self {
        self.module_config_sources = Some(sources);
        self
    }
    /// Turns off the resolvers for `Query.node`, `Query.nodes` and the fields of namespace types. Not
    /// needed if the schema does not have these fields.
    pub fn without_builtin_resolvers(mut self) -> Self {
        self.has_builtin_resolvers = false;
        self
    }
    /// Accepts `@resolver` on fields and types that have no resolver.
    pub fn with_lenient_resolver_validation(mut self, is_lenient: bool) -> Self {
        self.lenient_resolver_validation = is_lenient;
        self
    }
    pub fn with_checker_executor_factory(self, factory: Arc<dyn CheckerExecutorFactory>) -> Self {
        self.with_checker_executor_factory_creator(move |_| Ok(factory.clone()))
    }
    /// For a factory that needs the full schema.
    pub fn with_checker_executor_factory_creator(
        mut self,
        create: impl Fn(&EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable> + Send + Sync + 'static,
    ) -> Self {
        self.checker_executor_factory_creator = Arc::new(create);
        self
    }
    /// Can replace any resolver at startup, for example to run it elsewhere.
    pub fn with_proxy_resolver_factory(mut self, factory: Arc<dyn ProxyResolverFactory>) -> Self {
        self.proxy_resolver_factory = factory;
        self
    }
    /// By default documents are cached by their text.
    pub fn with_document_provider_factory(mut self, factory: DocumentProviderFactory) -> Self {
        self.document_provider_factory = factory;
        self
    }
    /// Told about failed resolvers, unless the service has its own exception handler.
    pub fn with_resolver_error_reporter(mut self, reporter: Arc<dyn ErrorReporter>) -> Self {
        self.engine_configuration.resolver_error_reporter = reporter;
        self
    }
    /// Turns failures of resolvers into errors, unless the service has its own exception handler.
    pub fn with_resolver_error_builder(mut self, builder: Arc<dyn ResolverErrorBuilder>) -> Self {
        self.resolver_error_builder = builder;
        self
    }
    pub fn with_data_fetcher_exception_handler(mut self, handler: Arc<dyn DataFetcherExceptionHandler>) -> Self {
        self.data_fetcher_exception_handler = Some(handler);
        self
    }
    pub fn with_meter_registry(mut self, meter_registry: MeterRegistry) -> Self {
        self.engine_configuration.meter_registry = Some(meter_registry);
        self
    }
    /// Several can be combined with `ChainedInstrumentation`.
    pub fn with_instrumentation(mut self, instrumentation: Arc<dyn Instrumentation>) -> Self {
        self.engine_configuration.instrumentation = instrumentation;
        self
    }
    pub fn with_resolver_instrumentation(mut self, instrumentation: Arc<dyn ViaductResolverInstrumentation>) -> Self {
        self.engine_configuration.resolver_instrumentation = instrumentation;
        self
    }
    /// All tenants share this codec, so that they understand the IDs of each other.
    pub fn with_global_id_codec(mut self, codec: Arc<dyn GlobalIDCodec>) -> Self {
        self.engine_configuration.global_id_codec = codec;
        self
    }
    /// For selective resolvers.
    pub fn with_mat_settings(mut self, settings: MatSettings) -> Self {
        self.engine_configuration.mat = settings;
        self
    }
    /// Reports fields that are missing from the output of a resolver as errors.
    pub fn with_missing_field_errors(mut self, is_enabled: bool) -> Self {
        self.engine_configuration.missing_field_errors_enabled = is_enabled;
        self
    }
    pub fn with_field_rss_origin_filtering_kill_switch(mut self, is_enabled: bool) -> Self {
        self.engine_configuration.field_rss_origin_filtering_kill_switch_enabled = is_enabled;
        self
    }
    /// Lets `@bypassPolicyCheck` in a query turn off access checks, and allows subscriptions.
    pub fn enable_airbnb_bypass_do_not_use(mut self, tenant_name_resolver: Arc<dyn TenantNameResolver>) -> Self {
        self.engine_configuration.tenant_name_resolver = tenant_name_resolver;
        self.engine_configuration.bypass_policy_check_directive_enabled = true;
        self.allow_subscriptions = true;
        self
    }
    /// Only for tests. Subscriptions can not be executed.
    pub fn allow_subscriptions(mut self, allow: bool) -> Self {
        self.allow_subscriptions = allow;
        self
    }

    /// Loads the schema and the modules, and validates them. An invalid module is a
    /// [`GraphQLBuildError`].
    pub async fn build(self) -> Result<StandardViaduct, Throwable> {
        let sources = self.module_config_sources()?;
        let schemas = SchemaRegistry::new(&self.schema_configuration, &self.resources)?;
        self.build_with(sources, Arc::new(schemas)).await
    }

    /// Uses the schemas of another service, also those that are not built yet. Everything else is new.
    pub async fn build_with_reused_schemas(self, existing: &StandardViaduct) -> Result<StandardViaduct, Throwable> {
        let sources = self.module_config_sources()?;
        self.build_with(sources, existing.engine_registry().schemas().clone()).await
    }

    fn module_config_sources(&self) -> Result<Vec<ModuleConfigSource>, Throwable> {
        let has_injector_factory = self.tenant_module_injector_factory.is_some();
        let is_service_defined =
            |source: &ModuleConfigSource| source.config().injection_strategy == InjectionStrategy::SE_DEFINED;
        if let Some(sources) = &self.module_config_sources {
            if let Some(source) = sources.iter().find(|source| !has_injector_factory && is_service_defined(source)) {
                return Err(IllegalArgumentException(format!(
                    "Explicit service-defined execution manifest {} from {} requires a TenantModuleInjectorFactory",
                    source.key(),
                    source.source()
                ))
                .into());
            }
            return Ok(sources.clone());
        }
        if has_injector_factory {
            return from_resources(None, self.resources.clone());
        }
        let sources = from_resources_if_present(self.resources.clone())?;
        let (skipped, sources): (Vec<_>, Vec<_>) = sources.into_iter().partition(is_service_defined);
        if !skipped.is_empty() {
            let keys: Vec<_> = skipped.iter().map(|source| source.key().to_string()).collect();
            warn!(
                "Skipping service-defined execution manifests because no TenantModuleInjectorFactory is configured: {}",
                keys.join(", ")
            );
        }
        Ok(sources)
    }

    async fn build_with(
        self,
        sources: Vec<ModuleConfigSource>,
        schemas: Arc<SchemaRegistry>,
    ) -> Result<StandardViaduct, Throwable> {
        let full_schema = schemas.full_schema().clone();
        let resolver_instrumentation = self.engine_configuration.resolver_instrumentation.clone();
        let mut factory = DispatcherRegistryFactory {
            checker_executor_factory: (self.checker_executor_factory_creator)(&full_schema)?,
            proxy_resolver_factory: self.proxy_resolver_factory.clone(),
            ..DispatcherRegistryFactory::new(&full_schema, resolver_instrumentation)
        };
        if !self.lenient_resolver_validation {
            factory.missing_resolver_validator = Arc::new(MissingResolverValidator::new((*full_schema).clone()));
        }
        let dispatcher_registry = self.dispatcher_registry(&factory, &full_schema, &sources).await;
        let dispatcher_registry = dispatcher_registry.map_err(to_build_error)?;

        let mut configuration = self.engine_configuration;
        configuration.data_fetcher_exception_handler = self.data_fetcher_exception_handler.unwrap_or_else(|| {
            Arc::new(ViaductDataFetcherExceptionHandler {
                error_reporter: configuration.resolver_error_reporter.clone(),
                error_builder: self.resolver_error_builder,
            })
        });
        let engine_factory = EngineFactory::new(full_schema, configuration, dispatcher_registry);
        let create_provider = self.document_provider_factory;
        let engines = EngineRegistry::new(schemas.clone(), move |id, schema| {
            let provider = create_provider(id, &schema);
            engine_factory.create_with_document_provider(schema, provider)
        });
        if !self.allow_subscriptions && schemas.base_schema()?.schema().schema_definition.subscription.is_some() {
            let message = "Viaduct does not currently support subscriptions.";
            return Err(GraphQLBuildError::new(message, None).into());
        }
        Ok(StandardViaduct::new(engines))
    }

    async fn dispatcher_registry(
        &self,
        factory: &DispatcherRegistryFactory,
        schema: &EngineSchema,
        sources: &[ModuleConfigSource],
    ) -> Result<Arc<DispatcherRegistry>, Throwable> {
        let builtin = if self.has_builtin_resolvers { builtin_modules(schema)? } else { Vec::new() };
        let injector_factory = self.tenant_module_injector_factory.as_deref();
        factory.create_from_configs(schema, sources, &builtin, injector_factory, &self.code).await
    }
}

/// Says what is wrong with the modules.
fn to_build_error(cause: Throwable) -> Throwable {
    let message = if cause.is::<MissingResolversException>() {
        (*cause).to_string()
    } else if let Some(invalid) = cause.downcast_ref::<RequiredSelectionsAreInvalid>() {
        let errors: Vec<_> = invalid.errors.iter().map(|error| error.message.as_str()).collect();
        format!("Found GraphQL validation errors: [{}]", errors.join(", "))
    } else if cause.is::<IllegalArgumentException>() {
        format!("Illegal Argument found : {}", &*cause)
    } else {
        "Invalid DispatcherRegistryFactory configuration. This is likely invalid schema or fragment configuration."
            .to_owned()
    };
    GraphQLBuildError::new(message, Some(cause)).into()
}
