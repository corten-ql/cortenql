// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/airbnb/EngineGraphQLJavaCompat.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;

// Kotlin line 6
pub trait EngineGraphQLJavaCompat {
    fn get_graph_ql(&self) -> GraphQL;
    fn create_engine_execution_context(&self, request_context: Option<KotlinAny>, incremental_execution: bool) -> EngineExecutionContext;
}
