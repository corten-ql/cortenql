// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/api/testing/featureapp/KotlinFeatureAppTestContractBase.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::type_::Type;
use vd_tenant_api::node_object::NodeObject;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_runtime::execution_registry_config_source_collector::ExecutionRegistryConfigSourceCollector;
use vd_service_api::tenant_module_injector_factory::SharedTenantModuleInjectorFactory;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::guice_code_injector::GuiceCodeInjector;

// Kotlin line 21
pub struct KotlinFeatureAppTestContractBase {
    pub validate_resolver_completeness: bool,
    injector: Injector,
    pub guice_code_injector: Inferred,
    global_id_codec: Inferred,
    derived_class_package_prefix: String,
    tenant_registry_path: String,
    overrides_bootstrapper: bool,
}

impl KotlinFeatureAppTestContractBase {
    pub fn new() -> Self {
        Self { validate_resolver_completeness: true, injector: todo!("derive property at Kotlin line 32"), guice_code_injector: todo!("derive property at Kotlin line 33"), global_id_codec: GlobalIDCodecDefault, derived_class_package_prefix: todo!("translate SafeQualifiedExpression at Kotlin line 38").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 38")), tenant_registry_path: todo!("derive property at Kotlin line 41"), overrides_bootstrapper: todo!("translate CallExpression at Kotlin line 51").todo!("translate CallExpression at Kotlin line 52").todo!("translate CallExpression at Kotlin line 53") }
    }

    pub fn fail_if_file_based_registry_absent(&self) {
        if self.overrides_bootstrapper || !self.validate_resolver_completeness { return };
        let resource = Thread::current_thread()::context_class_loader::get_resource(self.tenant_registry_path);
        todo!("translate CallExpression at Kotlin line 59");
    }

    pub fn module_config_sources(&self) -> Vec<ModuleConfigSource> { ExecutionRegistryConfigSourceCollector::from_resource_paths(vec![self.tenant_registry_path]) }

    pub fn tenant_module_injector_factory(&self) -> TenantModuleInjectorFactory { SharedTenantModuleInjectorFactory::new(self.guice_code_injector) }

    pub fn grt_package_prefix(&self) -> String { self.derived_class_package_prefix }

    pub fn create_global_id_string<T>(&self, type_: Type<T>, internal_id: String) -> String { self.global_id_codec.serialize(type_.name, internal_id) }

    pub fn get_internal_id<T>(&self, global_id: String) -> String {
        todo!("translate DestructuringDeclaration at Kotlin line 86");
        return internal_id;
    }
}
