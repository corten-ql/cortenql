// Draft only. Source core/service/wiring/src/main/kotlin/viaduct/service/ViaductBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::stable_api::StableApi;
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_shared_scoping::schema_scope_definitions::SchemaScopeDefinitions;
use vd_shared_scoping::schema_scoping::SchemaScoping;
use vd_shared_scoping::schema_scoping_manifest::SchemaScopingManifest;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;

// Kotlin line 24
pub struct ViaductBuilder {
    builder: Inferred,
}

impl ViaductBuilder {
    pub fn new() -> Self {
        Self { builder: StandardViaduct::Builder::new() }
    }

    pub fn with_tenant_module_injector_factory(&self, tenant_module_injector_factory: TenantModuleInjectorFactory) -> Inferred { todo!("translate CallExpression at Kotlin line 55") }

// REVIEW excluded engine selector:     pub fn with_flag_manager(&self, flag_manager: FlagManager) -> Inferred { todo!("translate CallExpression at Kotlin line 61") }

    pub fn with_scoped_schemas(&self, scoped_schemas: Vec<SchemaScopeInfo>) -> Inferred { todo!("translate CallExpression at Kotlin line 77") }

    pub fn with_meter_registry(&self, meter_registry: MeterRegistry) -> Inferred { todo!("translate CallExpression at Kotlin line 97") }

    pub fn with_resolver_error_reporter(&self, resolver_error_reporter: ErrorReporter) -> Inferred { todo!("translate CallExpression at Kotlin line 109") }

    pub fn with_data_fetcher_error_builder(&self, resolver_error_builder: ResolverErrorBuilder) -> Inferred { todo!("translate CallExpression at Kotlin line 121") }

    pub fn with_global_id_codec(&self, global_id_codec: GlobalIDCodec) -> Inferred { todo!("translate CallExpression at Kotlin line 134") }

    pub fn with_checker_executor_factory_creator(&self, factory_creator: Box<dyn Fn(EngineSchema) -> CheckerExecutorFactory>) -> Inferred { todo!("translate CallExpression at Kotlin line 148") }

    pub fn with_proxy_resolver_factory(&self, proxy_resolver_factory: ProxyResolverFactory) -> Inferred { todo!("translate CallExpression at Kotlin line 159") }

    pub fn with_lenient_resolver_validation(&self, lenient: bool) -> Inferred { todo!("translate CallExpression at Kotlin line 169") }

    pub fn build(&self) -> Viaduct { self.builder.build() }
}

// Kotlin line 181
pub trait SchemaScopeInfo {
    fn schema_id(&self) -> SchemaId;
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchemaScopeInfo_Base {
    pub schema_id: SchemaId,
}

impl SchemaScopeInfo_Base {
    pub fn new() -> Self {
        Self { schema_id: SchemaId::base }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchemaScopeInfo_Scoped {
    pub id: String,
    pub scopes_to_apply: HashSet<String>,
    pub schema_id: SchemaId,
}

impl SchemaScopeInfo_Scoped {
    pub fn new(id: String, scopes_to_apply: HashSet<String>) -> Self {
        Self { id, scopes_to_apply, schema_id: SchemaId::Scoped::new(id, scopes_to_apply) }
    }
}

pub struct SchemaScopeInfo_Companion {

}

impl SchemaScopeInfo_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_resources(&self) -> Vec<SchemaScopeInfo> { declared_in(SchemaScopingManifest::load()) }

    pub fn from_resources(&self, ids: HashSet<String>) -> Vec<SchemaScopeInfo> { select(declared_in(SchemaScopingManifest::load()), ids) }

    pub fn declared_in(&self, scoping: Option<SchemaScoping>) -> Vec<SchemaScopeInfo> {
        todo!("translate CallExpression at Kotlin line 247");
        return scoping.scoped_schemas.to_sorted_map().todo!("translate CallExpression at Kotlin line 252");
    }

    pub fn select(&self, declared: Vec<SchemaScopeInfo>, ids: HashSet<String>) -> Vec<SchemaScopeInfo> {
        let declared_ids = declared.todo!("translate CallExpression at Kotlin line 260");
        let undeclared = ids - declared_ids.to_set();
        todo!("translate CallExpression at Kotlin line 262");
        return declared.todo!("translate CallExpression at Kotlin line 266");
    }
}

// Kotlin line 271
pub fn to_scope_config(receiver: SchemaScopeInfo) -> ScopeConfig { todo!("translate WhenExpression at Kotlin line 272") }
