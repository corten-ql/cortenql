// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/ViaductScopedSchemaIntegrationTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::schema_scope_validation_error::SchemaScopeValidationError;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 29
pub struct ViaductScopedSchemaIntegrationTest {
    subject: StandardViaduct,
// REVIEW excluded engine selector:     flag_manager: Inferred,
}

impl ViaductScopedSchemaIntegrationTest {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { subject: todo!("derive property at Kotlin line 50"), flag_manager: MockFlagManager::runtime_flags_enabled }
    }

    pub fn execute_scoped_query_successfully(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 63") }

    pub fn execute_scoped_query_with_different_configuration_methods(&self, method: SchemaConfigMethod, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 106") }

    pub fn execute_scoped_query_with_complex_types(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 166") }

    pub fn scoped_schema_excludes_fields_from_other_scopes(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 252") }

    pub fn fails_to_execute_query_with_unregistered_schema_id(&self) { todo!("translate CallExpression at Kotlin line 323") }

    pub fn build_fails_when_query_field_lacks_scope_directive(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 361").trim_indent();
        let exception = todo!("translate CallExpression at Kotlin line 371");
        todo!("translate CallExpression at Kotlin line 388");
    }

    pub fn register_and_query_multiple_independent_scoped_schemas(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 396") }
}

pub struct ViaductScopedSchemaIntegrationTest_Companion {

}

impl ViaductScopedSchemaIntegrationTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn schema_configurations(&self) -> Vec<Arguments> { SchemaConfigMethod::entries::todo!("translate CallExpression at Kotlin line 45") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViaductScopedSchemaIntegrationTest_SchemaConfigMethod {
    FROM_SDL,
    FROM_RESOURCES,
    FROM_SCHEMA
}
