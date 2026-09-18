// Draft only. Source core/service/wiring/src/main/kotlin/viaduct/service/BasicViaductFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;
use vd_service_api::viaduct::Viaduct;
use vd_service_api::tenant_module_injector_factory::NaiveTenantModuleInjectorFactory;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 8
pub struct BasicViaductFactory {

}

impl BasicViaductFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, tenant_module_injector_factory: TenantModuleInjectorFactory, scoped_schemas: Vec<SchemaScopeInfo>) -> Viaduct { ViaductBuilder::new()::with_tenant_module_injector_factory(tenant_module_injector_factory)::with_scoped_schemas(scoped_schemas)::build() }
}
