// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/ChainedModernGJInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::checker_executor::CheckerExecutor;
use crate::shadow_field_execution::ShadowFieldExecutionComparison;

// Kotlin line 15
pub struct ChainedModernGJInstrumentation {
    pub gj_instrumentations: Vec<ViaductModernGJInstrumentation>,
}

impl ChainedModernGJInstrumentation {
    pub fn new(gj_instrumentations: Vec<ViaductModernGJInstrumentation>) -> Self {
        Self { gj_instrumentations }
    }

    pub fn begin_incremental_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<IncrementalExecutionInstrumentationContext> {
        let contexts = self.gj_instrumentations.todo!("translate CallExpression at Kotlin line 33");
        if contexts.is_empty() { return None };
        return todo!("translate ObjectLiteralExpression at Kotlin line 35");
    }

    pub fn instrument_execution_group_result(&self, result: ExecutionResult, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> ExecutionResult { self.gj_instrumentations.todo!("translate CallExpression at Kotlin line 49") }

    pub fn begin_fetch_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<()> { ChainedInstrumentationContext::new(self.gj_instrumentations.todo!("translate CallExpression at Kotlin line 58")) }

    pub fn begin_complete_object(&self, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> InstrumentationContext<KotlinAny> { ChainedInstrumentationContext::new(self.gj_instrumentations.todo!("translate CallExpression at Kotlin line 68")) }

    pub fn request_shadow_field_execution(&self, parameters: InstrumentationFieldParameters, state: Option<InstrumentationState>) -> Option<ShadowFieldExecutionComparison> { ShadowFieldExecutionComparison::combine(self.gj_instrumentations.todo!("translate CallExpression at Kotlin line 79")) }

    pub fn instrument_access_check(&self, checker_executor: CheckerExecutor, data_fetching_environment: DataFetchingEnvironment, parameters: InstrumentationExecutionStrategyParameters, state: Option<InstrumentationState>) -> CheckerExecutor {
        let mut instrumented_checker = checker_executor;
        todo!("translate ForExpression at Kotlin line 94");
        return instrumented_checker;
    }

    pub fn begin_node_fetching(&self, parameters: InstrumentNodeFetchingParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<KotlinAny>> { ChainedInstrumentationContext::new(self.gj_instrumentations.todo!("translate CallExpression at Kotlin line 106")) }
}
