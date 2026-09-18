// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/CheckerExecutorFactoryCreator.kt
use std::collections::{HashMap, HashSet};
use crate::engine_schema::EngineSchema;

// Kotlin line 5
pub trait CheckerExecutorFactoryCreator {
    fn create(&self, schema: EngineSchema) -> CheckerExecutorFactory;
}
