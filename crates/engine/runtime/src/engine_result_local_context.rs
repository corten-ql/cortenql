// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/EngineResultLocalContext.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct EngineResultLocalContext {
    pub root_engine_result: ObjectEngineResultImpl,
    pub current_object_engine_result: ObjectEngineResultImpl,
    pub query_engine_result: ObjectEngineResultImpl,
    pub execution_strategy_params: Option<ExecutionStrategyParameters>,
    pub execution_context: Option<ExecutionContext>,
}

impl EngineResultLocalContext {
    pub fn new(root_engine_result: ObjectEngineResultImpl, current_object_engine_result: ObjectEngineResultImpl, query_engine_result: ObjectEngineResultImpl, execution_strategy_params: Option<ExecutionStrategyParameters>, execution_context: Option<ExecutionContext>) -> Self {
        Self { root_engine_result, current_object_engine_result, query_engine_result, execution_strategy_params, execution_context }
    }
}
