use std::sync::Arc;

use vd_engine_runtime::tenant_loading::module_config_bootstrapper::CodeRegistry;
use vd_service_api::tenant_module_injector_factory::{SharedTenantModuleInjectorFactory, TenantModuleInjectorFactory};
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_shared_errors::throwable::Throwable;
use vd_shared_utils::class_loader::ClassLoader;

use crate::schema_scope_info::SchemaScopeInfo;
use crate::viaduct_builder::ViaductBuilder;

/// Creates a service with the base schema and with default settings. [`ViaductBuilder`] has more of them.
pub async fn create(resources: Arc<dyn ClassLoader>, code: CodeRegistry) -> Result<StandardViaduct, Throwable> {
    let injector_factory = Arc::new(SharedTenantModuleInjectorFactory::naive());
    create_with(resources, code, injector_factory, [SchemaScopeInfo::BASE]).await
}

/// Like [`create`], with injectors for the modules and the schemas that clients can use.
pub async fn create_with(
    resources: Arc<dyn ClassLoader>,
    code: CodeRegistry,
    injector_factory: Arc<dyn TenantModuleInjectorFactory>,
    scoped_schemas: impl IntoIterator<Item = SchemaScopeInfo>,
) -> Result<StandardViaduct, Throwable> {
    let builder = ViaductBuilder::new(resources, code).with_tenant_module_injector_factory(injector_factory);
    builder.with_scoped_schemas(scoped_schemas)?.build().await
}
