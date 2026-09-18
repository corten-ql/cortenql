// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/ViaductOSSEndToEndTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 26
pub trait ViaductOSSEndToEndTest {
    fn subject(&self) -> StandardViaduct;
    fn schema_configuration(&self) -> SchemaConfiguration;
    fn schema_id(&self) -> Scoped;
// REVIEW excluded engine selector:     fn flag_manager(&self) -> Inferred { MockFlagManager::runtime_flags_enabled }
    fn sdl(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 41").trim_indent() }
    fn set_up(&self) -> Inferred { create_subject(false) }
    fn create_subject(&self, engine2_enabled: bool) {
        self.schema_id = SchemaId::Scoped::new("public".to_owned(), set_of("viaduct-public".to_owned()));
        self.schema_configuration = SchemaConfiguration::from_sdl(self.sdl, set_of(self.schema_id.to_scope_config()));
// REVIEW excluded engine selector:         self.subject = StandardViaduct::Builder::new()::with_flag_manager(MockFlagManager::for_engine(engine2_enabled, self.flag_manager))::todo!("translate CallExpression at Kotlin line 56")::with_schema_configuration(self.schema_configuration)::build();
    }
    fn get_applied_scopes_on_public_returns_viaduct_public(&self) {
        let scopes = self.subject.get_applied_scopes(self.schema_id);
        assert_eq!(set_of("viaduct-public".to_owned()), scopes);
    }
    fn get_applied_scopes_on_invalid_schema_throws(&self) {
        todo!("translate CallExpression at Kotlin line 72");
    }
    fn viaduct_returns_null_for_a_valid_query(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 80") }
    fn viaduct_returns_failure_for_an_invalid_query(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 105") }
    fn execute_async_returns_error_for_missing_schema(&self) { todo!("translate CallExpression at Kotlin line 125") }
    fn default_execution_returns_an_error_when_the_base_schema_is_not_registered(&self) { todo!("translate CallExpression at Kotlin line 137") }
    fn handles_exceptions_from_data_fetchers_gracefully(&self) { todo!("translate CallExpression at Kotlin line 157") }
    fn executes_query_with_variables_and_operation_name(&self) { todo!("translate CallExpression at Kotlin line 196") }
    fn mk_schema(&self, sdl: String, wiring: RuntimeWiring) -> EngineSchema { EngineSchema::new(SchemaGenerator::new()::make_executable_schema(SchemaParser::new()::parse(sdl), wiring)) }
}
