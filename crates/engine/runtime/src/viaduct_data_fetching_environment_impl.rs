// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ViaductDataFetchingEnvironmentImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;

// Kotlin line 8
pub struct ViaductDataFetchingEnvironmentImpl {
    delegate: DataFetchingEnvironment,
    pub engine_execution_context: EngineExecutionContext,
}

impl ViaductDataFetchingEnvironmentImpl {
    pub fn new(delegate: DataFetchingEnvironment, engine_execution_context: EngineExecutionContext) -> Self {
        Self { delegate, engine_execution_context }
    }
}
