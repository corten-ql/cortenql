// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/ScopeFilteringIntrospectionTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_impl::EngineImpl;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 19
pub struct ScopeFilteringIntrospectionTest {
    subject: StandardViaduct,
    schema_id: Scoped,
    schema_configuration: SchemaConfiguration,
// REVIEW excluded engine selector:     flag_manager: Inferred,
    sdl: String,
}

impl ScopeFilteringIntrospectionTest {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { subject: todo!("derive property at Kotlin line 27"), schema_id: todo!("derive property at Kotlin line 28"), schema_configuration: todo!("derive property at Kotlin line 29"), flag_manager: MockFlagManager::runtime_flags_enabled, sdl: todo!("translate StringTemplateExpression at Kotlin line 34") }
    }

    fn set_up(&self, engine2_enabled: bool) {
        self.schema_id = SchemaId::Scoped::new("public".to_owned(), set_of("publicScope".to_owned()));
        self.schema_configuration = SchemaConfiguration::from_sdl(self.sdl, set_of(self.schema_id.to_scope_config()));
// REVIEW excluded engine selector:         self.subject = StandardViaduct::Builder::new()::with_flag_manager(MockFlagManager::for_engine(engine2_enabled, self.flag_manager))::with_lenient_resolver_validation()::with_data_fetcher_exception_handler(mockk())::with_schema_configuration(self.schema_configuration)::with_null_query_resolvers(self.schema_configuration)::build();
    }

    pub fn introspection_results_exclude_fields_from_unregistered_scopes(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 66") }
}
