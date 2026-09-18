// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/BatchExecutionContext.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 5
pub trait BatchExecutionContext {
    fn invocation_context_for(&self, selector: KotlinAny) -> EngineExecutionContext;
}

// Kotlin line 11
pub fn invocation_context_for(receiver: EngineExecutionContext, selector: KotlinAny) -> EngineExecutionContext { todo!("translate SafeQualifiedExpression at Kotlin line 12").unwrap_or_else(|| self) }
