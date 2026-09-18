// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/ScopeInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::composite_local_context::is_engine2;
use crate::composite_local_context::is_introspective;

// Kotlin line 13
pub struct ScopeInstrumentation {

}

impl ScopeInstrumentation {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn instrument_execution_context(&self, execution_context: ExecutionContext, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> ExecutionContext {
        if execution_context.graph_ql_context.is_engine2 { return execution_context };
        let current_execution_context = todo!("translate CallExpression at Kotlin line 21");
        return execution_context.todo!("translate CallExpression at Kotlin line 24");
    }
}
