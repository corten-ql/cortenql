// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/CheckerExecutorFactory.kt
use std::collections::{HashMap, HashSet};
use crate::engine_schema::EngineSchema;

// Kotlin line 5
pub trait CheckerExecutorFactory {
    fn checker_executor_for_field(&self, schema: EngineSchema, type_name: String, field_name: String) -> Option<CheckerExecutor>;
    fn checker_executor_for_type(&self, schema: EngineSchema, type_name: String) -> Option<CheckerExecutor>;
}
