// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/AdaptedExecutionStrategy.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub trait AdaptedExecutionStrategy {
    fn resolve_field_with_info(&self, execution_context: ExecutionContext, parameters: ExecutionStrategyParameters) -> KotlinAny;
}
