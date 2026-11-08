use std::sync::Arc;

use vd_engine_api::checker_executor::CheckerExecutorFactory;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_engine_runtime::query_plan::cached::MeterRegistry;
use vd_engine_runtime::tenant_loading::module_config_bootstrapper::CodeRegistry;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_service_runtime::builder::Builder;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_utils::class_loader::ClassLoader;

use crate::schema_scope_info::SchemaScopeInfo;

/// Creates a service from the schema and the modules in the resources of an application.
#[derive(Clone)]
pub struct ViaductBuilder(Builder);
impl ViaductBuilder {
    /// The code is what the configs of the modules refer to by name. The JVM finds it and the
    /// resources on its class path.
    pub fn new(resources: Arc<dyn ClassLoader>, code: CodeRegistry) -> Self {
        Self(StandardViaduct::builder().with_resources(resources).with_code(code))
    }

    /// Uses these modules and not those in the resources.
    pub fn with_module_config_sources(self, sources: Vec<ModuleConfigSource>) -> Self {
        Self(self.0.with_module_config_sources(sources))
    }
    /// Called once at startup for each tenant whose config asks for an injector of the service.
    /// Without it, only modules that need no such injector are loaded.
    pub fn with_tenant_module_injector_factory(self, factory: Arc<dyn TenantModuleInjectorFactory>) -> Self {
        Self(self.0.with_tenant_module_injector_factory(factory))
    }
    /// Clients can use exactly these schemas. By default, that is the base schema. Fails if there are none.
    pub fn with_scoped_schemas(
        self,
        scoped_schemas: impl IntoIterator<Item = SchemaScopeInfo>,
    ) -> Result<Self, Throwable> {
        let mut scopes = scoped_schemas.into_iter().map(|it| it.0).peekable();
        if scopes.peek().is_none() {
            let message = "with_scoped_schemas requires at least one view to register. Pass SchemaScopeInfo::BASE to \
                           serve the unscoped schema.";
            return Err(IllegalArgumentException(message.into()).into());
        }
        Ok(Self(self.0.with_schema_configuration(SchemaConfiguration::default().with_scopes(scopes))))
    }
    pub fn with_meter_registry(self, meter_registry: MeterRegistry) -> Self {
        Self(self.0.with_meter_registry(meter_registry))
    }
    /// Told about failed resolvers.
    pub fn with_resolver_error_reporter(self, reporter: Arc<dyn ErrorReporter>) -> Self {
        Self(self.0.with_resolver_error_reporter(reporter))
    }
    /// Turns failures of resolvers into errors.
    pub fn with_resolver_error_builder(self, builder: Arc<dyn ResolverErrorBuilder>) -> Self {
        Self(self.0.with_resolver_error_builder(builder))
    }
    /// All tenants share this codec, so that they understand the IDs of each other.
    pub fn with_global_id_codec(self, codec: Arc<dyn GlobalIDCodec>) -> Self {
        Self(self.0.with_global_id_codec(codec))
    }
    /// Creates the access checks for the full schema. Upstream plans to replace this.
    pub fn with_checker_executor_factory_creator(
        self,
        create: impl Fn(&EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable> + Send + Sync + 'static,
    ) -> Self {
        Self(self.0.with_checker_executor_factory_creator(create))
    }
    /// Can replace any resolver at startup, for example to run it elsewhere.
    pub fn with_proxy_resolver_factory(self, factory: Arc<dyn ProxyResolverFactory>) -> Self {
        Self(self.0.with_proxy_resolver_factory(factory))
    }
    /// Accepts `@resolver` on fields and types that have no resolver.
    pub fn with_lenient_resolver_validation(self, is_lenient: bool) -> Self {
        Self(self.0.with_lenient_resolver_validation(is_lenient))
    }

    pub async fn build(self) -> Result<StandardViaduct, Throwable> {
        self.0.build().await
    }
}
