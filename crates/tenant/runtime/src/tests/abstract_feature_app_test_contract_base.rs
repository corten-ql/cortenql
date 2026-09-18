// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/api/testing/featureapp/AbstractFeatureAppTestContractBase.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_runtime::module_config_bootstrapper::ModuleConfigBootstrapper;
use vd_service_wiring::viaduct_builder::SchemaScopeInfo;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;

// Kotlin line 26
pub struct AbstractFeatureAppTestContractBase {
    sdl: String,
    pub validate_resolver_completeness: bool,
// REVIEW excluded engine selector:     flag_manager: Inferred,
    pub viaduct_builder: Builder,
    pub viaduct_service: Viaduct,
}

impl AbstractFeatureAppTestContractBase {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { sdl: todo!("translate CallExpression at Kotlin line 39"), validate_resolver_completeness: false, flag_manager: MockFlagManager::new(), viaduct_builder: todo!("derive property at Kotlin line 73"), viaduct_service: todo!("derive property at Kotlin line 74") }
    }

    pub fn sdl(&self) -> String { self.sdl }

    pub fn module_config_sources(&self) -> Vec<ModuleConfigSource> { todo!("missing body at Kotlin line 50") }

    pub fn tenant_module_injector_factory(&self) -> TenantModuleInjectorFactory { todo!("missing body at Kotlin line 53") }

    pub fn grt_package_prefix(&self) -> Option<String> { None }

    pub fn guice_modules(&self) -> Vec<Module> { vec![] }

    pub fn with_viaduct_builder(&self, builder_update: Inferred) {
        self.viaduct_builder.apply(builder_update);
    }

    pub fn with_scoped_schemas(&self, scoped_schemas: Vec<SchemaScopeInfo>) {
        todo!("translate CallExpression at Kotlin line 94");
        let scope_configs = scoped_schemas.todo!("translate CallExpression at Kotlin line 98").to_set();
        self.viaduct_builder = self.viaduct_builder.with_schema_configuration(SchemaConfiguration::from_sdl(sdl(), scope_configs));
    }

    pub fn init_viaduct_builder(&self) {
        if !todo!("translate CallableReferenceExpression at Kotlin line 113").is_initialized {
// REVIEW excluded engine selector:             self.viaduct_builder = StandardViaduct::Builder::new()::with_flag_manager(self.flag_manager)::with_lenient_resolver_validation(!self.validate_resolver_completeness)::with_tenant_module_injector_factory(tenant_module_injector_factory())::with_executor_registry_config_sources(module_config_sources(), grt_package_prefix())::with_schema_configuration(SchemaConfiguration::from_sdl(sdl()));
        };
    }

    pub fn execute(&self, query: String, variables: HashMap<String, Option<KotlinAny>>, schema_id: SchemaId, request_context: Option<KotlinAny>) -> Standard {
        return todo!("translate CallExpression at Kotlin line 133");
    }

    pub fn default_schema_id(&self) -> SchemaId { SchemaId::base }

    pub fn field_resolver_executor_for(&self, type_name: String, field_name: String) -> Option<FieldResolverExecutor> {
        try_build_viaduct_service();
        let schema = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 157")).engine_registry.get_schema(SchemaId::base);
        let coordinate = todo!("translate BinaryExpression at Kotlin line 158");
        return todo!("translate CallExpression at Kotlin line 159");
    }

    pub fn try_build_viaduct_service(&self) {
        if !todo!("translate CallableReferenceExpression at Kotlin line 175").is_initialized {
            todo!("translate TryExpression at Kotlin line 176");
        };
    }
}
