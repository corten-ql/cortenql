// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/NoOpCheckerExecutorFactoryImpl.kt
use std::collections::{HashMap, HashSet};
use crate::engine_schema::EngineSchema;

// Kotlin line 7
pub struct NoOpCheckerExecutorFactoryImpl {

}

impl NoOpCheckerExecutorFactoryImpl {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn checker_executor_for_field(&self, schema: EngineSchema, type_name: String, field_name: String) -> Option<CheckerExecutor> { None }

    pub fn checker_executor_for_type(&self, schema: EngineSchema, type_name: String) -> Option<CheckerExecutor> { None }
}
