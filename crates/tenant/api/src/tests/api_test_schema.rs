// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testschema/ApiTestSchema.kt
use std::collections::{HashMap, HashSet};
use crate::tests::test_schema::TestSchema;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 12
pub trait ApiTestSchema {
    fn sdl(&self) -> String { todo!("translate PostfixExpression at Kotlin line 136").value.trim_indent() }
    fn schema(&self) -> EngineSchema;
    fn create_schema(&self, sdl: String) -> EngineSchema {
        let tdr = SchemaParser::new()::parse(sdl);
        DefaultSchemaFactory::add_defaults(tdr, true);
        return EngineSchema::new(SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring));
    }
}
