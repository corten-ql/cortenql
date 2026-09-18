// Draft only. Source core/engine/runtime/src/testFixtures/kotlin/viaduct/engine/runtime/SchemaUtils.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 9
pub fn create_schema(sdl: String) -> EngineSchema {
    let tdr = SchemaParser::new()::parse(sdl);
    return EngineSchema::new(SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring));
}
