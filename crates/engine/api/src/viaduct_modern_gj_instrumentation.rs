// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/ViaductModernGJInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use crate::checker_executor::CheckerExecutor;
use crate::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 31
pub trait ViaductModernGJInstrumentation {
    fn begin_incremental_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<IncrementalExecutionInstrumentationContext> { None }
    fn instrument_execution_group_result(&self, result: ExecutionResult, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> ExecutionResult { result }
    fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()> {
        return no_op();
    }
    fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> { None }
    fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> {
        return no_op();
    }
    fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> CheckerExecutor {
        return checker_executor;
    }
    fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> {
        return no_op();
    }
}

pub struct ViaductModernGJInstrumentation_Companion {

}

impl ViaductModernGJInstrumentation_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_standard_instrumentation(&self, std_instrumentation: Instrumentation) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 51") }
}
